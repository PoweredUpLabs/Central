//! Runs one prompt for an agent (`AGT.RUN.510.502.COR`): its own command template, or its
//! cloud provider with the saved key. Nothing else answers for an agent.
//!
//! These runs offer the provider no tools, so they can't act on anything: they only return
//! text. Saved keys are used for the connection and removed from anything that is kept.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use central_plugin_sdk::{Host, ObjectSnapshot};
use serde_json::Value;

use crate::agent::oneshot::OneShotCli;
use crate::agent::provider::{
    build_provider, AgentProvider, ChatMessage, ProviderConnection, ProviderEntry, ProviderError,
    ProviderEvent, ProviderRegistry, ProviderRequest, ProviderUsage, ProviderWire,
};
use crate::agent::rules::{build_system_prompt, collect_rules};
use crate::agent::run::{AgentSafety, RunContext, RunRecorder, RunStatus, SessionRegistry};

const AGENT_TEMPLATE_KEY: &str = "oneshot_template";
pub(crate) const AGENT_PROVIDER_KEY: &str = "provider";
pub(crate) const AGENT_MODEL_KEY: &str = "cloud_model_id";
const AGENT_PROMPT_KEY: &str = "system_prompt";

/// What a stopped run says.
pub const STOPPED_MESSAGE: &str = "Stopped by the owner.";

const MAX_ERROR_CHARS: usize = 300;

/// Opens a provider connection. Tests pass a fake one.
pub type ConnectProvider =
    Arc<dyn Fn(&ProviderConnection) -> Result<Arc<dyn AgentProvider>, ProviderError> + Send + Sync>;

/// The real adapters. The native Anthropic and Gemini ones don't send requests yet, so they
/// fail here with a clear message instead of returning an empty reply.
pub fn default_connect() -> ConnectProvider {
    Arc::new(|connection| {
        if matches!(
            connection.entry.wire,
            ProviderWire::Anthropic | ProviderWire::Gemini
        ) {
            return Err(ProviderError::Message(format!(
                "Central can't send requests to {} yet",
                connection.entry.display_name
            )));
        }
        build_provider(connection).map(Arc::from)
    })
}

/// How an agent runs, from its own properties.
#[derive(Debug, Clone)]
pub(super) enum RunPlan {
    Template(String),
    Provider { entry: ProviderEntry, model: String },
}

/// Template first, then the provider; an agent with neither can't run.
pub(super) fn plan_for(agent: &ObjectSnapshot) -> Result<RunPlan, String> {
    if let Some(template) = text_prop(agent, AGENT_TEMPLATE_KEY) {
        return Ok(RunPlan::Template(template));
    }
    let entry = text_prop(agent, AGENT_PROVIDER_KEY)
        .and_then(|id| ProviderRegistry::entry_for_agent(&id))
        // Custom and Azure presets need an address the agent has no property for yet.
        .filter(|e| !e.base_url.is_empty() && !e.base_url.contains('{'))
        .ok_or_else(|| format!("{} has no provider set up yet.", agent.title))?;
    let model = text_prop(agent, AGENT_MODEL_KEY)
        .or_else(|| entry.default_models.first().cloned())
        .ok_or_else(|| format!("{} has no model set up yet.", agent.title))?;
    Ok(RunPlan::Provider { entry, model })
}

/// One prompt to run.
pub(super) struct Job<'a> {
    pub session_id: &'a str,
    pub space_id: &'a str,
    pub conversation_id: &'a str,
    pub prompt: &'a str,
    /// Earlier messages of the same chat, oldest first, as `user` and `assistant`.
    pub history: &'a [ChatMessage],
}

/// How a run ended. `recorder` is set once the agent was actually called.
pub(super) struct Attempt {
    pub result: Result<String, String>,
    pub recorder: Option<RunRecorder>,
}

impl Attempt {
    fn not_started(message: String) -> Self {
        Self {
            result: Err(message),
            recorder: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// Claimed; the task is still To do.
    Preparing,
    /// The task is In progress.
    Running,
    /// The result is being written; too late to stop.
    Finishing,
    /// Stopped with the plugin; the result is dropped.
    Aborted,
}

/// Handle on a run in progress, so it can be stopped from another thread.
pub(super) struct RunControl {
    state: Mutex<(Phase, Option<Arc<dyn AgentProvider>>)>,
}

impl RunControl {
    pub fn new() -> Self {
        Self {
            state: Mutex::new((Phase::Preparing, None)),
        }
    }

    fn state(&self) -> MutexGuard<'_, (Phase, Option<Arc<dyn AgentProvider>>)> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Preparing to Running. False when the run was aborted.
    pub fn begin(&self) -> bool {
        self.advance(Phase::Preparing, Phase::Running)
    }

    /// Running to Finishing. False when the run was aborted.
    pub fn finish(&self) -> bool {
        self.advance(Phase::Running, Phase::Finishing)
    }

    fn advance(&self, from: Phase, to: Phase) -> bool {
        let mut st = self.state();
        if st.0 != from {
            return false;
        }
        st.0 = to;
        true
    }

    pub fn is_aborted(&self) -> bool {
        self.state().0 == Phase::Aborted
    }

    /// Drop the run. True when its task had already gone In progress.
    pub fn abort(&self) -> bool {
        let was_running = {
            let mut st = self.state();
            match st.0 {
                Phase::Finishing | Phase::Aborted => return false,
                before => {
                    st.0 = Phase::Aborted;
                    before == Phase::Running
                }
            }
        };
        self.cancel();
        was_running
    }

    /// Ask the provider to stop.
    pub fn cancel(&self) {
        let provider = self.state().1.clone();
        if let Some(provider) = provider {
            provider.cancel();
        }
    }

    fn attach(&self, provider: Arc<dyn AgentProvider>) {
        self.state().1 = Some(provider);
    }
}

/// Run the prompt and wait for the reply. Stop all reaches it through the session registry.
pub(super) fn run(
    host: &dyn Host,
    agent: &ObjectSnapshot,
    job: &Job<'_>,
    plan: &RunPlan,
    connect: &ConnectProvider,
    safety: &AgentSafety,
    control: &Arc<RunControl>,
) -> Attempt {
    let (provider, api_key, provider_id, model) = match plan {
        RunPlan::Template(template) => match OneShotCli::from_template(template) {
            Ok(cli) => {
                let cli: Arc<dyn AgentProvider> = Arc::new(cli);
                (cli, None, String::new(), "delegate".to_string())
            }
            Err(e) => return Attempt::not_started(could_not_finish(agent, &e.to_string(), None)),
        },
        RunPlan::Provider { entry, model } => {
            let Ok(api_key) = host.secret(&format!("provider.{}.api_key", entry.id)) else {
                return Attempt::not_started(format!(
                    "Central couldn't read {}'s API key for {}.",
                    agent.title, entry.display_name
                ));
            };
            let api_key = api_key.filter(|k| !k.trim().is_empty());
            if entry.requires_api_key && api_key.is_none() {
                return Attempt::not_started(format!(
                    "{} has no API key saved for {} yet.",
                    agent.title, entry.display_name
                ));
            }
            let connection = ProviderConnection {
                entry: entry.clone(),
                api_key: api_key.clone(),
                model: model.clone(),
            };
            match connect(&connection) {
                Ok(p) => (p, api_key, entry.id.clone(), model.clone()),
                Err(e) => {
                    return Attempt::not_started(could_not_finish(
                        agent,
                        &e.to_string(),
                        api_key.as_deref(),
                    ))
                }
            }
        }
    };

    let mut recorder = RunRecorder::new(RunContext {
        agent_id: agent.id.clone(),
        agent_name: agent.title.clone(),
        space_id: job.space_id.to_string(),
        provider_id,
        provider_grantee: grantee_key(&agent.id),
        model,
        conversation_id: Some(job.conversation_id.to_string()).filter(|c| !c.is_empty()),
    });
    let request = ProviderRequest {
        messages: messages(host, agent, job, plan),
        tools: None,
    };

    control.attach(provider.clone());
    let sessions = &safety.sessions;
    let hook = control.clone();
    sessions.register(
        job.session_id,
        &agent.title,
        Box::new(move || hook.cancel()),
    );
    let _session = SessionGuard {
        sessions,
        id: job.session_id,
    };
    if control.is_aborted() {
        return Attempt::not_started(STOPPED_MESSAGE.into());
    }

    let reply = match provider.start(request) {
        Ok(stream) => read_reply(stream.collect(), &mut recorder),
        Err(e) => Reply::Failed(e.to_string()),
    };
    let stopped = sessions.is_stopped(job.session_id) || control.is_aborted();
    let key = api_key.as_deref();
    let (status, result) = match reply {
        _ if stopped => (RunStatus::Stopped, Err(STOPPED_MESSAGE.to_string())),
        Reply::Cancelled => (RunStatus::Stopped, Err(STOPPED_MESSAGE.to_string())),
        Reply::Failed(e) => (RunStatus::Failed, Err(could_not_finish(agent, &e, key))),
        Reply::Text(t) if t.is_empty() => (
            RunStatus::Failed,
            Err(could_not_finish(agent, "the reply was empty", None)),
        ),
        Reply::Text(t) => (RunStatus::Done, Ok(remove_key(&t, key))),
    };
    recorder.status = status;
    Attempt {
        result,
        recorder: Some(recorder),
    }
}

/// Takes the session off the Stop all list however the run ends.
struct SessionGuard<'a> {
    sessions: &'a SessionRegistry,
    id: &'a str,
}

impl Drop for SessionGuard<'_> {
    fn drop(&mut self) {
        self.sessions.unregister(self.id);
    }
}

enum Reply {
    Text(String),
    Failed(String),
    Cancelled,
}

fn read_reply(events: Vec<ProviderEvent>, recorder: &mut RunRecorder) -> Reply {
    let mut text = String::new();
    let mut usage = ProviderUsage::default();
    let mut ended = None;
    for event in events {
        match event {
            ProviderEvent::TextDelta(delta) => text.push_str(&delta),
            // Counts are running totals, so the last one stands.
            ProviderEvent::Done { usage: u } => {
                usage.input_tokens = u.input_tokens.or(usage.input_tokens);
                usage.output_tokens = u.output_tokens.or(usage.output_tokens);
            }
            ProviderEvent::Error(e) => ended = Some(Reply::Failed(e)),
            ProviderEvent::Cancelled => ended = Some(Reply::Cancelled),
            // No tools are offered, so a call here is never run.
            ProviderEvent::ToolCall { .. } => {}
        }
    }
    recorder.add_tokens(
        usage
            .input_tokens
            .unwrap_or(0)
            .saturating_add(usage.output_tokens.unwrap_or(0)),
    );
    ended.unwrap_or_else(|| Reply::Text(text.trim().to_string()))
}

fn messages(
    host: &dyn Host,
    agent: &ObjectSnapshot,
    job: &Job<'_>,
    plan: &RunPlan,
) -> Vec<ChatMessage> {
    let mut out = Vec::new();
    let mut prompt = job.prompt.to_string();
    match plan {
        // A command takes one prompt, so the chat so far goes in front of it.
        RunPlan::Template(_) if !job.history.is_empty() => {
            let earlier: Vec<String> = job
                .history
                .iter()
                .map(|m| {
                    let who = if m.role == "user" { "Owner" } else { "You" };
                    format!("{who}: {}", m.content)
                })
                .collect();
            prompt = format!(
                "The chat so far:\n{}\n\nReply to this:\n{prompt}",
                earlier.join("\n")
            );
        }
        // The prompt is one argument of the command; it must never read as an option.
        RunPlan::Template(_) if prompt.starts_with('-') => prompt.insert(0, ' '),
        RunPlan::Template(_) => {}
        RunPlan::Provider { .. } => {
            let system = build_system_prompt(
                &text_prop(agent, AGENT_PROMPT_KEY).unwrap_or_default(),
                &collect_rules(host, job.space_id, &agent.id),
            );
            if !system.is_empty() {
                out.push(message("system", system));
            }
            out.extend_from_slice(job.history);
        }
    }
    out.push(message("user", prompt));
    out
}

pub(super) fn message(role: &str, content: String) -> ChatMessage {
    ChatMessage {
        role: role.into(),
        content,
    }
}

/// The agent's switch on Privacy & sharing.
pub(super) fn grantee_key(agent_id: &str) -> String {
    format!("ai:{agent_id}")
}

fn could_not_finish(agent: &ObjectSnapshot, error: &str, key: Option<&str>) -> String {
    // A command's own error output can hold credentials, so only the fact is kept.
    const EXITED: &str = " exited with an error";
    let error = match error.find(EXITED) {
        Some(at) => &error[..at + EXITED.len()],
        None => error,
    };
    let error: String = remove_key(error, key)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(MAX_ERROR_CHARS)
        .collect();
    format!(
        "{} couldn't finish: {}.",
        agent.title,
        error.trim_end_matches('.')
    )
}

fn remove_key(text: &str, key: Option<&str>) -> String {
    match key.map(str::trim).filter(|k| !k.is_empty()) {
        Some(key) => text.replace(key, "[removed]"),
        None => text.to_string(),
    }
}

pub(crate) fn text_prop(snap: &ObjectSnapshot, key: &str) -> Option<String> {
    snap.properties
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_string)
}
