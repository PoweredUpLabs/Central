//! Agent Hub: delegation, dispatcher and usage (`PLG.AIX.510.502.COR`, CNTRL-F-017 / #143).
//!
//! The front-desk agent hands a request to another agent as an ordinary Task. The
//! plugin's **Agent** property marks who does it and **Conversation** records the chat
//! it came from. The [`dispatch::Dispatcher`] runs queued Tasks, one per agent at a time,
//! and posts each result back into that chat. Everything goes through the plugin
//! [`Host`], so core holds no AI code.

pub mod delegate;
pub mod dispatch;
pub mod usage;

use std::collections::BTreeMap;

use central_plugin_sdk::{serde_json::Value, ContributedGrantee, Host, HostError, ObjectQuery};

pub use delegate::{delegate, DelegateCaller, DelegateRefusal, DelegateRequest, DELEGATE_TOOL};
pub use dispatch::{
    AgentRunner, ChatSink, DispatchOutcome, Dispatcher, HostChatSink, ProviderRunner, RunOutcome,
};
pub use usage::{usage_totals, UsageRow};

/// Core Task type key.
pub const TASK_TYPE: &str = "task";
/// The AI plugin's Agent type key.
pub const AGENT_TYPE: &str = "system/agent";
/// #141's Agent run type key.
pub const AGENT_RUN_TYPE: &str = "agent_run";
/// Chat message objects (shared with Central Talk's turn sink).
pub const MESSAGE_TYPE: &str = "conversation_message";

/// Objects property: the Agent that does a Task (#140's **Agent**, also on Task).
pub const PROP_AGENT: &str = "agent";
/// Objects property: the chat a Task came from (#141's **Conversation**, also on Task).
pub const PROP_CONVERSATION: &str = "conversation";
pub const PROP_STATUS: &str = "status";
pub const PROP_PRIORITY: &str = "priority";
pub const PROP_DESCRIPTION: &str = "description";
/// Tool grants on an Agent: a list of tool names, or a map tool → allow, ask or never (#141).
pub const PROP_TOOL_GRANTS: &str = "mcp_tool_grants";
pub const PROP_SCOPED_SPACES: &str = "scoped_spaces";

pub const STATUS_TODO: &str = "To do";
pub const STATUS_IN_PROGRESS: &str = "In progress";
pub const STATUS_DONE: &str = "Done";

/// Plugin setting that holds the front-desk agent id (`AGT.CMD.110.202.DSK`).
pub const SETTING_FRONT_DESK: &str = "hub.front_desk_agent";

/// Exact tier names (Local, Private remote, Public remote).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentTier {
    Local,
    PrivateRemote,
    PublicRemote,
}

impl AgentTier {
    pub fn label(self) -> &'static str {
        match self {
            Self::Local => "Local",
            Self::PrivateRemote => "Private remote",
            Self::PublicRemote => "Public remote",
        }
    }

    fn ledger_key(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::PrivateRemote => "private-remote",
            Self::PublicRemote => "public-remote",
        }
    }

    fn parse(raw: &str) -> Option<Self> {
        match raw
            .trim()
            .to_ascii_lowercase()
            .replace(['_', ' '], "-")
            .as_str()
        {
            "local" => Some(Self::Local),
            "private-remote" => Some(Self::PrivateRemote),
            "public-remote" => Some(Self::PublicRemote),
            _ => None,
        }
    }
}

/// One Agent object as the hub sees it.
#[derive(Debug, Clone, PartialEq)]
pub struct AgentRecord {
    pub id: String,
    pub space_id: String,
    pub name: String,
    /// Provider label shown on the Agents card.
    pub provider: String,
    pub tier: AgentTier,
    pub can_see_private: bool,
    pub system_prompt: String,
    /// Model id from `cloud_model_id`, when set.
    pub model: Option<String>,
    /// Spaces the agent may work in: its own Space plus any listed in `scoped_spaces`.
    pub spaces: Vec<String>,
    grants: Option<Value>,
}

impl AgentRecord {
    pub fn from_snapshot(snap: &central_plugin_sdk::ObjectSnapshot) -> Self {
        let p = &snap.properties;
        let routing = str_prop(p, "routing_preference").unwrap_or("hybrid_local_first");
        let tier = str_prop(p, "provider_tier")
            .and_then(AgentTier::parse)
            .unwrap_or(if routing == "local_only" {
                AgentTier::Local
            } else {
                AgentTier::PublicRemote
            });
        let can_see_private = p
            .get("can_see_private")
            .and_then(Value::as_bool)
            .unwrap_or(tier == AgentTier::Local);
        let provider = str_prop(p, "provider")
            .map(str::to_string)
            .unwrap_or_else(|| routing_label(routing).to_string());
        let mut spaces = vec![snap.space_id.clone()];
        for s in ids(p.get(PROP_SCOPED_SPACES)) {
            if !spaces.contains(&s) {
                spaces.push(s);
            }
        }
        let name = if snap.title.trim().is_empty() {
            "Untitled agent".to_string()
        } else {
            snap.title.clone()
        };
        Self {
            id: snap.id.clone(),
            space_id: snap.space_id.clone(),
            name,
            provider,
            tier,
            can_see_private,
            system_prompt: str_prop(p, "system_prompt").unwrap_or_default().to_string(),
            model: str_prop(p, "cloud_model_id").map(str::to_string),
            spaces,
            grants: p.get(PROP_TOOL_GRANTS).cloned(),
        }
    }

    /// Whether the agent's Tool grants allow `tool` (any answer but `never`).
    pub fn has_grant(&self, tool: &str) -> bool {
        match &self.grants {
            Some(Value::Array(list)) => list.iter().any(|v| v.as_str() == Some(tool)),
            Some(Value::Object(map)) => map
                .get(tool)
                .and_then(Value::as_str)
                .is_some_and(|answer| answer != "never"),
            Some(Value::String(s)) => s.split(',').any(|t| t.trim() == tool),
            _ => false,
        }
    }

    pub fn works_in(&self, space_id: &str) -> bool {
        self.spaces.iter().any(|s| s == space_id)
    }

    /// Privacy & sharing grantee key for this agent's provider.
    pub fn grantee_key(&self) -> String {
        format!("ai:agent/{}", self.id)
    }

    /// Put the agent on Privacy & sharing so the owner can switch it off.
    pub fn ensure_grantee(&self, host: &dyn Host) -> Result<(), HostError> {
        host.ensure_contributed_grantee(ContributedGrantee::new(
            self.grantee_key(),
            format!("{} (agent)", self.name),
            self.tier.ledger_key(),
        ))
    }
}

/// One agent Task.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskRecord {
    pub id: String,
    pub space_id: String,
    pub title: String,
    pub body: String,
    pub agent_id: Option<String>,
    pub conversation_id: Option<String>,
    pub status: String,
    pub priority: String,
}

impl TaskRecord {
    pub fn from_snapshot(snap: &central_plugin_sdk::ObjectSnapshot) -> Self {
        let p = &snap.properties;
        Self {
            id: snap.id.clone(),
            space_id: snap.space_id.clone(),
            title: snap.title.clone(),
            body: str_prop(p, PROP_DESCRIPTION)
                .unwrap_or_default()
                .to_string(),
            agent_id: ids(p.get(PROP_AGENT)).into_iter().next(),
            conversation_id: ids(p.get(PROP_CONVERSATION)).into_iter().next(),
            status: str_prop(p, PROP_STATUS).unwrap_or(STATUS_TODO).to_string(),
            priority: str_prop(p, PROP_PRIORITY).unwrap_or_default().to_string(),
        }
    }

    /// Queue order: High, Medium, Low, then no priority.
    pub fn priority_rank(&self) -> u8 {
        match self.priority.trim().to_ascii_lowercase().as_str() {
            "high" => 0,
            "medium" => 1,
            "low" => 2,
            _ => 3,
        }
    }

    /// Board column for this Task (`AGT.CMD.230.101.DSK`).
    pub fn column(&self) -> &'static str {
        if self.status.eq_ignore_ascii_case(STATUS_DONE) {
            STATUS_DONE
        } else if self.status.eq_ignore_ascii_case(STATUS_IN_PROGRESS) {
            STATUS_IN_PROGRESS
        } else {
            STATUS_TODO
        }
    }
}

/// Every Agent object.
pub fn agents(host: &dyn Host) -> Result<Vec<AgentRecord>, HostError> {
    Ok(host
        .query(&ObjectQuery::of_type(AGENT_TYPE).limit(500))?
        .iter()
        .map(AgentRecord::from_snapshot)
        .collect())
}

pub fn agent(host: &dyn Host, agent_id: &str) -> Result<Option<AgentRecord>, HostError> {
    Ok(agents(host)?.into_iter().find(|a| a.id == agent_id))
}

/// Every Task whose Agent property is set, in created order.
pub fn agent_tasks(host: &dyn Host) -> Result<Vec<TaskRecord>, HostError> {
    Ok(host
        .query(&ObjectQuery::of_type(TASK_TYPE).limit(2000))?
        .iter()
        .map(TaskRecord::from_snapshot)
        .filter(|t| t.agent_id.is_some())
        .collect())
}

/// Front-desk agent: the saved choice when it still exists, else the first Agent.
pub fn front_desk(host: &dyn Host) -> Result<Option<AgentRecord>, HostError> {
    let all = agents(host)?;
    let saved = match host.setting(SETTING_FRONT_DESK) {
        Some(central_plugin_sdk::SettingValue::Text(id)) => Some(id),
        _ => None,
    };
    if let Some(id) = saved {
        if let Some(found) = all.iter().find(|a| a.id == id) {
            return Ok(Some(found.clone()));
        }
    }
    Ok(all.into_iter().next())
}

pub(crate) fn str_prop<'a>(p: &'a BTreeMap<String, Value>, key: &str) -> Option<&'a str> {
    match p.get(key)? {
        Value::String(s) if !s.trim().is_empty() => Some(s.as_str()),
        Value::Array(list) => list.first().and_then(Value::as_str),
        _ => None,
    }
}

/// Object ids from an Objects property: a string, or a list of strings.
pub(crate) fn ids(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::String(s)) if !s.trim().is_empty() => vec![s.clone()],
        Some(Value::Array(list)) => list
            .iter()
            .filter_map(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .map(str::to_string)
            .collect(),
        _ => Vec::new(),
    }
}

fn routing_label(routing: &str) -> &'static str {
    match routing {
        "local_only" => "Local model",
        "cloud_only" => "Cloud model",
        "hybrid_cloud_first" => "Cloud first",
        _ => "Local first",
    }
}

// ---- Plugin runtime -------------------------------------------------------------------------

static DISPATCHER: std::sync::OnceLock<Dispatcher> = std::sync::OnceLock::new();
static SCANNER_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The plugin's one dispatcher.
pub fn dispatcher() -> &'static Dispatcher {
    DISPATCHER.get_or_init(Dispatcher::new)
}

/// Scan once with the shell's AI host, providers from each agent's **Provider**.
pub fn scan_now() -> Option<Vec<DispatchOutcome>> {
    crate::voice::app::host_ctx::with_ai_host(|host| {
        let runner = ProviderRunner {
            resolve: |agent: &AgentRecord| dispatch::provider_from_host(host, agent),
        };
        dispatcher()
            .scan(host, &runner, &HostChatSink { host })
            .unwrap_or_else(|e| {
                tracing::warn!(error = %e, "hub: scan failed");
                Vec::new()
            })
    })
}

/// Start the background scan: now, then every [`dispatch::SCAN_INTERVAL_SECS`] while the
/// plugin is on. Safe to call twice.
pub fn start_scanner() {
    use std::sync::atomic::Ordering;
    if SCANNER_ON.swap(true, Ordering::SeqCst) {
        return;
    }
    let spawned = std::thread::Builder::new()
        .name("ai-hub-dispatch".into())
        .spawn(|| {
            while SCANNER_ON.load(Ordering::SeqCst) {
                let _ = scan_now();
                for _ in 0..dispatch::SCAN_INTERVAL_SECS {
                    if !SCANNER_ON.load(Ordering::SeqCst) {
                        return;
                    }
                    std::thread::sleep(std::time::Duration::from_secs(1));
                }
            }
        });
    if spawned.is_err() {
        SCANNER_ON.store(false, Ordering::SeqCst);
    }
}

/// Stop the background scan (plugin off).
pub fn stop_scanner() {
    SCANNER_ON.store(false, std::sync::atomic::Ordering::SeqCst);
}

/// Front-desk `delegate` call: create the Task, then scan straight away.
pub fn delegate_and_scan(
    host: &dyn Host,
    ctx: &DelegateCaller,
    req: &DelegateRequest,
) -> Result<String, DelegateRefusal> {
    let id = delegate(host, ctx, req)?;
    dispatcher().record_depth(&id, ctx.depth);
    std::thread::spawn(|| {
        let _ = scan_now();
    });
    Ok(id)
}
