//! What the agent pages show (CNTRL-F-020, #948): plain rows read from the vault, the
//! approval queue and the running sessions. The shell turns them into Slint rows.

use std::collections::BTreeMap;

use central_plugin_sdk::{
    EffectClass, Host, HostError, ObjectQuery, ObjectSnapshot, RegisteredMcpTool, SettingValue,
};
use chrono::{DateTime, Local, TimeZone};
use serde_json::Value;

use super::hub::chat::CONVERSATION_PREFIX;
use super::hub::delegate::scoped_spaces;
use super::hub::runner::{text_prop, AGENT_MODEL_KEY, AGENT_PROVIDER_KEY};
use super::hub::{SETTING_FRONT_DESK_AGENT, TASK_AGENT_KEY, TASK_RUN_KEY, TASK_TYPE};
use super::policy::{
    allowed_grants, default_grant, parse_tool_grants, AgentScope, ToolGrant, TOOL_GRANTS_KEY,
};
use super::provider::{ProviderRegistry, RUNTIME_PREFIX};
use super::run::{
    find_run, run_tool_calls, AgentSafety, ChangeRecord, PendingApproval, RunStatus,
    ToolCallRecord, AGENT_RUN_TYPE,
};
use super::runtime::RuntimeRegistry;
use crate::mcp::schema;

const AGENT_TYPE: &str = "system/agent";
/// Background tasks on the home page.
const TASK_ROWS: usize = 5;
const MEMORY_ROWS: usize = 5;
const PROCEDURE_TAG: &str = "Procedure";
/// Delegating needs its own allow, so without one it is refused.
const DELEGATE: &str = "delegate";

/// Chip colour by meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tone {
    #[default]
    Ready,
    Running,
    Waiting,
    Done,
    Idle,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Row {
    pub id: String,
    pub name: String,
    pub detail: String,
    pub initials: String,
    pub status: String,
    pub tone: Tone,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
    pub id: String,
    pub agent: String,
    pub initials: String,
    pub when: String,
    pub action: String,
    pub ask: String,
    pub tool: String,
    pub target: String,
    pub effect: String,
    pub outside: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub title: String,
    pub detail: String,
    pub icon: &'static str,
    pub can_undo: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunView {
    pub title: String,
    pub detail: String,
    pub status: String,
    pub tone: Tone,
    pub can_undo: bool,
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelRow {
    /// `runtime:<id>|<model>`, for [`use_model`].
    pub id: String,
    pub name: String,
    pub detail: String,
    pub active: bool,
    pub can_use: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantRow {
    pub tool: String,
    pub title: String,
    pub detail: String,
    pub grant: ToolGrant,
    pub choices: Vec<ToolGrant>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantGroup {
    pub title: String,
    pub rows: Vec<GrantRow>,
}

/// What the plugin host can't tell about an object.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ObjectFacts {
    pub title: String,
    /// Milliseconds since 1970.
    pub created_at: i64,
}

/// What the shell knows and the plugin doesn't.
pub struct PageContext<'a> {
    pub space_names: &'a BTreeMap<String, String>,
    pub object: &'a dyn Fn(&str) -> Option<ObjectFacts>,
    pub now: DateTime<Local>,
}

impl PageContext<'_> {
    fn space_name(&self, id: &str) -> String {
        self.space_names.get(id).cloned().unwrap_or_default()
    }

    fn title(&self, id: &str) -> String {
        (self.object)(id).map_or_else(|| "a deleted object".into(), |f| f.title)
    }

    fn created(&self, id: &str) -> i64 {
        (self.object)(id).map_or(0, |f| f.created_at)
    }

    /// "Today, 1:50 PM"; nothing for an object with no time.
    fn day_time(&self, id: &str) -> String {
        let at = self.created(id);
        match Local.timestamp_millis_opt(at).single() {
            Some(at) if self.created(id) > 0 => day_time(at, self.now),
            _ => String::new(),
        }
    }
}

fn day_time(at: DateTime<Local>, now: DateTime<Local>) -> String {
    let day = match (now.date_naive() - at.date_naive()).num_days() {
        0 => "Today".to_string(),
        1 => "Yesterday".to_string(),
        _ => at.format("%b %-d").to_string(),
    };
    format!("{day}, {}", at.format("%-I:%M %p"))
}

fn ago(at: &str, now: DateTime<Local>) -> String {
    let Ok(at) = DateTime::parse_from_rfc3339(at) else {
        return String::new();
    };
    let at = at.with_timezone(&Local);
    match (now - at).num_minutes() {
        ..=0 => "Just now".into(),
        m @ 1..=59 => format!("{m} min ago"),
        m @ 60..=1439 => format!("{} h ago", m / 60),
        _ => day_time(at, now),
    }
}

/// "Front Desk" is "FD", "Marlow" is "M".
pub fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|w| w.chars().find(|c| c.is_alphanumeric()))
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}

/// "create_task" is "Create task".
fn humanise(name: &str) -> String {
    let words = name.replace(['_', '-', '.'], " ");
    let words = words.trim();
    let mut chars = words.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// The tool's own name, without the plugin in front of it.
fn short_name(tool: &str) -> &str {
    tool.rsplit(['/', ':']).next().unwrap_or(tool)
}

/// Lowercase the first letter, unless the word is an acronym.
fn mid_sentence(text: &str) -> String {
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(a), Some(b)) if !b.is_uppercase() => {
            a.to_lowercase().chain([b]).chain(chars).collect()
        }
        _ => text.to_string(),
    }
}

fn effect_of(tool: &str, catalog: &[RegisteredMcpTool]) -> EffectClass {
    if let Some(def) = schema::tool(tool) {
        return def.effect;
    }
    catalog
        .iter()
        .find(|t| t.qualified == tool)
        .map_or(EffectClass::Outside, |t| t.tool.effective_effect())
}

fn catalog(host: &dyn Host) -> Vec<RegisteredMcpTool> {
    host.mcp_catalog().unwrap_or_default()
}

/// Every agent, by name.
pub fn all_agents(host: &dyn Host) -> Result<Vec<ObjectSnapshot>, HostError> {
    let mut rows = host.query(&ObjectQuery::of_type(AGENT_TYPE))?;
    rows.sort_by_key(|a| (a.title.to_lowercase(), a.id.clone()));
    Ok(rows)
}

/// The agent that answers when none is named: the one picked for the front desk, else the first.
pub fn front_desk<'a>(host: &dyn Host, agents: &'a [ObjectSnapshot]) -> Option<&'a ObjectSnapshot> {
    match host.setting(SETTING_FRONT_DESK_AGENT) {
        Some(SettingValue::Text(id)) if !id.is_empty() => agents.iter().find(|a| a.id == id),
        _ => None,
    }
    .or_else(|| agents.first())
}

/// Does a session or an approval belong to this agent? Session ids hold the agent's id; ones
/// that hold no known agent go by name.
fn owned_by(agent: &ObjectSnapshot, agents: &[ObjectSnapshot], session: &str, name: &str) -> bool {
    if session.contains(&agent.id) {
        return true;
    }
    !agents.iter().any(|a| session.contains(&a.id)) && agent.title == name
}

fn provider_name(agent: &ObjectSnapshot) -> String {
    text_prop(agent, AGENT_PROVIDER_KEY)
        .and_then(|id| ProviderRegistry::entry_for_agent(&id))
        .map(|e| e.display_name)
        .or_else(|| text_prop(agent, "oneshot_template").map(|_| "Runs its own command".into()))
        .unwrap_or_else(|| "No provider set up yet".into())
}

/// The agent's row: what it waits on, else what it is doing, else ready.
fn agent_row(
    agent: &ObjectSnapshot,
    agents: &[ObjectSnapshot],
    tasks: &[ObjectSnapshot],
    desk: Option<&str>,
    safety: &AgentSafety,
) -> Row {
    let waits = safety
        .approvals
        .pending()
        .iter()
        .any(|p| owned_by(agent, agents, &p.session_id, &p.agent_name));
    let session = safety
        .sessions
        .running()
        .into_iter()
        .find(|(id, name)| owned_by(agent, agents, id, name));
    let (status, tone) = if waits {
        ("Needs your OK", Tone::Waiting)
    } else if session.is_some() {
        ("Running", Tone::Running)
    } else {
        ("Ready", Tone::Ready)
    };
    let detail = match &session {
        Some((id, _)) => tasks
            .iter()
            .find(|t| *id == format!("delegate-{}-{}", agent.id, t.id))
            .map_or_else(|| "Working now".into(), |t| t.title.clone()),
        None if desk == Some(agent.id.as_str()) => "Front desk".into(),
        None => provider_name(agent),
    };
    Row {
        id: agent.id.clone(),
        name: agent.title.clone(),
        detail,
        initials: initials(&agent.title),
        status: status.into(),
        tone,
    }
}

/// The Agents card.
pub fn agents(host: &dyn Host, safety: &AgentSafety) -> Result<Vec<Row>, HostError> {
    let agents = all_agents(host)?;
    let tasks = delegated_tasks(host)?;
    let desk = front_desk(host, &agents).map(|a| a.id.clone());
    Ok(agents
        .iter()
        .map(|a| agent_row(a, &agents, &tasks, desk.as_deref(), safety))
        .collect())
}

/// The Running now page: every agent, and sessions whose agent is gone.
pub fn running(host: &dyn Host, safety: &AgentSafety) -> Result<Vec<Row>, HostError> {
    let known = all_agents(host)?;
    let mut rows = agents(host, safety)?;
    for row in rows.iter_mut().filter(|r| r.tone == Tone::Ready) {
        row.status = "Idle".into();
        row.tone = Tone::Idle;
    }
    rows.extend(
        safety
            .sessions
            .running()
            .into_iter()
            .filter(|(id, name)| !known.iter().any(|a| owned_by(a, &known, id, name)))
            .map(|(_, name)| Row {
                id: String::new(),
                initials: initials(&name),
                name,
                detail: "Working now".into(),
                status: "Running".into(),
                tone: Tone::Running,
            }),
    );
    rows.sort_by_key(|r| match r.tone {
        Tone::Waiting => 0,
        Tone::Running => 1,
        _ => 2,
    });
    Ok(rows)
}

/// Tasks handed to an agent.
fn delegated_tasks(host: &dyn Host) -> Result<Vec<ObjectSnapshot>, HostError> {
    Ok(host
        .query(&ObjectQuery::of_type(TASK_TYPE))?
        .into_iter()
        .filter(|t| text_prop(t, TASK_AGENT_KEY).is_some())
        .collect())
}

fn run_status(run: &ObjectSnapshot) -> (String, Tone) {
    let status = text_prop(run, "run_status").unwrap_or_else(|| "Done".into());
    let tone = match RunStatus::parse(&status) {
        Some(RunStatus::Running) => Tone::Running,
        Some(RunStatus::Waiting) => Tone::Waiting,
        Some(RunStatus::Done) => Tone::Done,
        Some(RunStatus::Failed) => Tone::Failed,
        _ => Tone::Idle,
    };
    (status, tone)
}

/// The run's task when it had one, else its own title.
fn run_title(run: &ObjectSnapshot, tasks: &[ObjectSnapshot]) -> String {
    tasks
        .iter()
        .find(|t| text_prop(t, TASK_RUN_KEY).as_deref() == Some(run.id.as_str()))
        .map_or_else(|| run.title.clone(), |t| t.title.clone())
}

/// The Background tasks card: tasks an agent is on, then the newest runs. A run's row opens
/// its page; a task that still runs has no run yet, so its id is empty.
pub fn background_tasks(host: &dyn Host, ctx: &PageContext<'_>) -> Result<Vec<Row>, HostError> {
    let tasks = delegated_tasks(host)?;
    let mut rows: Vec<Row> = tasks
        .iter()
        .filter(|t| text_prop(t, "status").as_deref() == Some("In progress"))
        .map(|t| Row {
            name: t.title.clone(),
            detail: "Working now".into(),
            status: "Running".into(),
            tone: Tone::Running,
            ..Row::default()
        })
        .collect();
    let mut runs: Vec<(i64, ObjectSnapshot)> = host
        .query(&ObjectQuery::of_type(AGENT_RUN_TYPE))?
        .into_iter()
        .filter(|r| {
            !text_prop(r, "run_conversation").is_some_and(|c| c.starts_with(CONVERSATION_PREFIX))
        })
        .map(|r| (ctx.created(&r.id), r))
        .collect();
    runs.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.id.cmp(&b.1.id)));
    rows.extend(runs.iter().map(|(_, run)| {
        let (status, tone) = run_status(run);
        Row {
            id: run.id.clone(),
            name: run_title(run, &tasks),
            detail: ctx.day_time(&run.id),
            initials: String::new(),
            status,
            tone,
        }
    }));
    rows.truncate(TASK_ROWS);
    Ok(rows)
}

fn waiting_row(
    p: &PendingApproval,
    catalog: &[RegisteredMcpTool],
    now: DateTime<Local>,
) -> Waiting {
    let action = humanise(short_name(&p.tool));
    Waiting {
        id: p.id.to_string(),
        initials: initials(&p.agent_name),
        when: ago(&p.requested_at, now),
        ask: format!("{} wants to {}", p.agent_name, mid_sentence(&action)),
        agent: p.agent_name.clone(),
        action,
        tool: p.tool.clone(),
        target: p.target.clone().unwrap_or_default(),
        effect: p.summary.clone(),
        outside: !matches!(
            effect_of(&p.tool, catalog),
            EffectClass::Read | EffectClass::Write
        ),
    }
}

/// The Waiting on you list, oldest first.
pub fn waiting(host: &dyn Host, safety: &AgentSafety, now: DateTime<Local>) -> Vec<Waiting> {
    let pending = safety.approvals.pending();
    if pending.is_empty() {
        return Vec::new();
    }
    let catalog = catalog(host);
    pending
        .iter()
        .map(|p| waiting_row(p, &catalog, now))
        .collect()
}

/// The one approval this agent's chat shows.
pub fn waiting_for_agent(
    host: &dyn Host,
    safety: &AgentSafety,
    agent_id: &str,
    now: DateTime<Local>,
) -> Result<Option<Waiting>, HostError> {
    let pending = safety.approvals.pending();
    if pending.is_empty() {
        return Ok(None);
    }
    let agents = all_agents(host)?;
    let Some(agent) = agents.iter().find(|a| a.id == agent_id) else {
        return Ok(None);
    };
    Ok(pending
        .iter()
        .find(|p| owned_by(agent, &agents, &p.session_id, &p.agent_name))
        .map(|p| waiting_row(p, &catalog(host), now)))
}

/// Notes tagged Procedure.
pub fn procedures(host: &dyn Host, ctx: &PageContext<'_>) -> Result<Vec<Row>, HostError> {
    let mut notes: Vec<ObjectSnapshot> = host
        .query(&ObjectQuery::of_type("note"))?
        .into_iter()
        .filter(|n| match n.properties.get("tags") {
            Some(Value::Array(tags)) => tags.iter().any(|t| t.as_str() == Some(PROCEDURE_TAG)),
            Some(Value::String(tags)) => tags.split(',').any(|t| t.trim() == PROCEDURE_TAG),
            _ => false,
        })
        .collect();
    notes.sort_by_key(|n| (n.title.to_lowercase(), n.id.clone()));
    notes.truncate(MEMORY_ROWS);
    Ok(notes
        .into_iter()
        .map(|n| Row {
            detail: ctx.space_name(&n.space_id),
            id: n.id,
            name: n.title,
            ..Row::default()
        })
        .collect())
}

/// One run, step by step.
pub fn run_view(
    host: &dyn Host,
    ctx: &PageContext<'_>,
    run_id: &str,
) -> Result<RunView, HostError> {
    let run = find_run(host, run_id)?;
    let tasks = delegated_tasks(host)?;
    let agent = text_prop(&run, "run_agent")
        .and_then(|id| (ctx.object)(&id))
        .map_or_else(|| "an agent".into(), |f| f.title);
    let calls = run_tool_calls(&run);
    let steps: Vec<Step> = calls.iter().flat_map(|c| steps_of(c, ctx)).collect();
    let (status, tone) = run_status(&run);
    let count = match steps.len() {
        1 => "1 step".into(),
        n => format!("{n} steps"),
    };
    let detail: Vec<String> = [format!("Agent run by {agent}"), ctx.day_time(run_id), count]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect();
    let open = !matches!(
        RunStatus::parse(&status),
        Some(RunStatus::Undone | RunStatus::Running)
    );
    Ok(RunView {
        title: run_title(&run, &tasks),
        detail: detail.join(" · "),
        can_undo: open && steps.iter().any(|s| s.can_undo),
        status,
        tone,
        steps,
    })
}

fn steps_of(call: &ToolCallRecord, ctx: &PageContext<'_>) -> Vec<Step> {
    let action = humanise(short_name(&call.tool));
    if call.decision == "never" {
        return vec![Step {
            title: format!("Didn't {}", mid_sentence(&action)),
            detail: "Not allowed".into(),
            icon: "description",
            can_undo: false,
        }];
    }
    if call.changes.is_empty() {
        return vec![Step {
            title: action,
            detail: call.target.clone().unwrap_or_default(),
            icon: "description",
            can_undo: false,
        }];
    }
    call.changes
        .iter()
        .map(|change| match change {
            ChangeRecord::Created { object_id } => Step {
                title: format!("Created {}", ctx.title(object_id)),
                detail: "New object".into(),
                icon: "description",
                can_undo: true,
            },
            ChangeRecord::Updated {
                object_id,
                key,
                prior,
            } => Step {
                title: format!("Changed {} on {}", humanise(key), ctx.title(object_id)),
                detail: change_detail(call, key, prior),
                icon: "edit",
                can_undo: true,
            },
            ChangeRecord::Outside => Step {
                title: action.clone(),
                detail: match &call.target {
                    Some(target) => format!("{target} · outside Central, can't be undone"),
                    None => "Outside Central, can't be undone".into(),
                },
                icon: "language",
                can_undo: false,
            },
        })
        .collect()
}

/// "To do → Done", as far as the call's arguments say what the new value is.
fn change_detail(call: &ToolCallRecord, key: &str, prior: &Value) -> String {
    let prior = value_text(prior);
    let new = call
        .arguments
        .get("properties")
        .and_then(|p| p.get(key))
        .or_else(|| call.arguments.get(key))
        .map(value_text);
    match new {
        Some(new) => format!("{prior} → {new}"),
        None => format!("Was {}", mid_sentence(&prior)),
    }
}

fn value_text(value: &Value) -> String {
    let text = match value {
        Value::Null => String::new(),
        Value::Bool(true) => "Yes".into(),
        Value::Bool(false) => "No".into(),
        Value::String(s) => s.clone(),
        Value::Array(items) => items.iter().map(value_text).collect::<Vec<_>>().join(", "),
        other => other.to_string(),
    };
    if text.trim().is_empty() {
        return "Empty".into();
    }
    let short: String = text.chars().take(60).collect();
    if short.len() < text.len() {
        format!("{short}…")
    } else {
        short
    }
}

/// The agent's chat header.
pub fn agent_view(
    host: &dyn Host,
    ctx: &PageContext<'_>,
    safety: &AgentSafety,
    agent_id: &str,
) -> Result<Row, HostError> {
    let agents = all_agents(host)?;
    let agent = agents
        .iter()
        .find(|a| a.id == agent_id)
        .ok_or_else(|| HostError::NotFound(agent_id.to_string()))?;
    let mut row = agent_row(agent, &agents, &[], None, safety);
    let mut spaces = scoped_spaces(agent);
    if spaces.is_empty() {
        spaces.push(agent.space_id.clone());
    }
    let names: Vec<String> = spaces
        .iter()
        .map(|id| ctx.space_name(id))
        .filter(|n| !n.is_empty())
        .collect();
    row.detail = if names.is_empty() {
        String::new()
    } else {
        format!("Works in {}", names.join(", "))
    };
    if row.tone == Tone::Waiting {
        row.status = "Waiting on you".into();
    }
    Ok(row)
}

/// The models of the local runtimes that are up. Asks them over the loopback network, so not
/// for the UI thread.
pub fn local_models(
    host: &dyn Host,
    runtimes: &RuntimeRegistry,
) -> Result<Vec<ModelRow>, HostError> {
    let agents = all_agents(host)?;
    let desk = front_desk(host, &agents);
    let in_use = desk.map(|a| {
        (
            text_prop(a, AGENT_PROVIDER_KEY).unwrap_or_default(),
            text_prop(a, AGENT_MODEL_KEY).unwrap_or_default(),
        )
    });
    let mut rows = Vec::new();
    for runtime in runtimes.all() {
        if !runtime.detect() {
            continue;
        }
        let provider = format!("{RUNTIME_PREFIX}{}", runtime.id());
        for model in runtime.list_models().unwrap_or_default() {
            rows.push(ModelRow {
                id: format!("{provider}|{}", model.id),
                name: model.display_name.unwrap_or_else(|| model.id.clone()),
                detail: runtime.display_name().to_string(),
                active: in_use.as_ref() == Some(&(provider.clone(), model.id)),
                can_use: desk.is_some(),
            });
        }
    }
    Ok(rows)
}

/// Give the front desk agent this model. Returns what happened, in words.
pub fn use_model(host: &dyn Host, id: &str) -> Result<String, HostError> {
    let (provider, model) = id
        .split_once('|')
        .ok_or_else(|| HostError::NotFound(id.to_string()))?;
    let agents = all_agents(host)?;
    let agent = front_desk(host, &agents)
        .ok_or_else(|| HostError::NotFound("an agent to use it".into()))?;
    host.update_properties(
        &agent.id,
        BTreeMap::from([
            (AGENT_PROVIDER_KEY.to_string(), Value::from(provider)),
            (AGENT_MODEL_KEY.to_string(), Value::from(model)),
        ]),
    )?;
    Ok(format!(
        "{} now runs on {model} on this device.",
        agent.title
    ))
}

fn grants_of(agent: &ObjectSnapshot) -> BTreeMap<String, ToolGrant> {
    agent
        .properties
        .get(TOOL_GRANTS_KEY)
        .map(parse_tool_grants)
        .unwrap_or_default()
}

fn core_title(tool: &str) -> String {
    match tool {
        "list_spaces" => "List Spaces".into(),
        "get_object" => "Read objects".into(),
        "create_object" => "Create objects".into(),
        "update_properties" => "Change properties".into(),
        "query_view" => "Read views".into(),
        "create_task" => "Create tasks".into(),
        "complete_task" => "Complete tasks".into(),
        "append_note" => "Add to notes".into(),
        DELEGATE => "Hand work to another agent".into(),
        other => humanise(other),
    }
}

fn grant_detail(effect: EffectClass) -> &'static str {
    match effect {
        EffectClass::Read => "Reads in the Spaces you picked",
        EffectClass::Write => "Every change is logged and can be undone",
        EffectClass::OutsideDelete => "Deleting outside Central is never allowed",
        EffectClass::Money => "Spending money is never allowed",
        _ => "Goes outside Central, so it always asks",
    }
}

fn grant_row(
    tool: &str,
    title: String,
    effect: EffectClass,
    grants: &BTreeMap<String, ToolGrant>,
) -> GrantRow {
    let (default, choices) = if tool == DELEGATE {
        (ToolGrant::Never, vec![ToolGrant::Allow, ToolGrant::Never])
    } else {
        (default_grant(effect), allowed_grants(effect).to_vec())
    };
    GrantRow {
        tool: tool.to_string(),
        title,
        detail: grant_detail(effect).into(),
        grant: grants
            .get(tool)
            .copied()
            .filter(|g| choices.contains(g))
            .unwrap_or(default),
        choices,
    }
}

/// The Tool grants page: Central's own tools, then one group per connected server.
pub fn tool_grants(host: &dyn Host, agent_id: &str) -> Result<Vec<GrantGroup>, HostError> {
    let agents = all_agents(host)?;
    let agent = agents
        .iter()
        .find(|a| a.id == agent_id)
        .ok_or_else(|| HostError::NotFound(agent_id.to_string()))?;
    let grants = grants_of(agent);
    let mut groups = vec![GrantGroup {
        title: "Central".into(),
        rows: schema::TOOLS
            .iter()
            .map(|t| grant_row(t.name, core_title(t.name), t.effect, &grants))
            .collect(),
    }];
    let mut servers: BTreeMap<String, Vec<GrantRow>> = BTreeMap::new();
    for tool in catalog(host) {
        let title = humanise(short_name(&tool.qualified));
        let row = grant_row(
            &tool.qualified,
            title,
            tool.tool.effective_effect(),
            &grants,
        );
        servers.entry(tool.plugin_id).or_default().push(row);
    }
    groups.extend(servers.into_iter().map(|(plugin, rows)| GrantGroup {
        title: format!("{} · outside server", humanise(&plugin)),
        rows,
    }));
    Ok(groups)
}

/// Save one choice on Tool grants. A choice looser than the default is refused.
pub fn set_grant(host: &dyn Host, agent_id: &str, tool: &str, grant: &str) -> Result<(), String> {
    let grant = ToolGrant::parse(grant).ok_or("That isn't one of the choices.")?;
    let agents = all_agents(host).map_err(|e| e.to_string())?;
    let agent = agents
        .iter()
        .find(|a| a.id == agent_id)
        .ok_or("This agent no longer exists.")?;
    let mut scope = AgentScope {
        grants: grants_of(agent),
        ..AgentScope::default()
    };
    scope
        .set_grant(tool, Some(effect_of(tool, &catalog(host))), grant)
        .map_err(|e| e.to_string())?;
    host.update_properties(
        agent_id,
        BTreeMap::from([(TOOL_GRANTS_KEY.to_string(), scope.grants_value())]),
    )
    .map_err(|e| e.to_string())
}

/// Changes when an approval or a session comes or goes, so an open page knows to read again.
pub fn activity(safety: &AgentSafety) -> String {
    let approvals: Vec<String> = safety
        .approvals
        .pending()
        .iter()
        .map(|p| p.id.to_string())
        .collect();
    let sessions: Vec<String> = safety
        .sessions
        .running()
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    format!("{}|{}", approvals.join(","), sessions.join(","))
}
