//! Task dispatcher (`PLG.AIX.510.502.COR`): runs agent Tasks one per agent at a time and
//! posts each result back into the chat the Task came from.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Mutex;

use central_plugin_sdk::{serde_json::json, Host, HostError, ObjectQuery};

use super::{
    agent_tasks, agents, AgentRecord, TaskRecord, AGENT_RUN_TYPE, MESSAGE_TYPE, PROP_STATUS,
    STATUS_DONE, STATUS_IN_PROGRESS, STATUS_TODO,
};

/// What one agent turn produced.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunOutcome {
    pub reply: String,
    /// #141's Agent run for this turn, when one was made.
    pub run_id: Option<String>,
    pub tokens_in: u64,
    pub tokens_out: u64,
}

/// Runs an agent on a prompt as that agent's provider grantee.
pub trait AgentRunner: Send + Sync {
    fn run(
        &self,
        agent: &AgentRecord,
        task: &TaskRecord,
        prompt: &str,
    ) -> Result<RunOutcome, String>;
}

/// Where results and errors go.
pub trait ChatSink: Send + Sync {
    fn post(&self, conversation_id: &str, author: &str, text: &str, task_id: &str);
}

/// Posts into a chat as `conversation_message` objects (same shape as Central Talk turns).
pub struct HostChatSink<'a> {
    pub host: &'a dyn Host,
}

impl ChatSink for HostChatSink<'_> {
    fn post(&self, conversation_id: &str, author: &str, text: &str, task_id: &str) {
        if let Err(e) = post_message(self.host, conversation_id, author, text, task_id) {
            tracing::warn!(error = %e, conversation_id, "hub: result not posted");
        }
    }
}

fn post_message(
    host: &dyn Host,
    conversation_id: &str,
    author: &str,
    text: &str,
    task_id: &str,
) -> Result<(), HostError> {
    let space_id = host
        .query(&ObjectQuery::of_type(super::TASK_TYPE).limit(2000))?
        .into_iter()
        .find(|t| t.id == task_id)
        .map(|t| t.space_id)
        .ok_or_else(|| HostError::NotFound(task_id.to_string()))?;
    let mut props = BTreeMap::new();
    props.insert("conversation_id".into(), json!(conversation_id));
    props.insert("author".into(), json!(author));
    props.insert("body".into(), json!(text));
    props.insert("task_id".into(), json!(task_id));
    props.insert(
        "title".into(),
        json!(text.chars().take(120).collect::<String>()),
    );
    host.create_object(&space_id, MESSAGE_TYPE, props)?;
    Ok(())
}

/// What happened to one Task in a scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DispatchOutcome {
    Done {
        task_id: String,
    },
    Failed {
        task_id: String,
        error: String,
    },
    /// The provider was switched off for this agent on Privacy & sharing.
    Withheld {
        task_id: String,
    },
}

#[derive(Default)]
struct State {
    running: HashSet<String>,
    /// Tasks that failed or were withheld; skipped until [`Dispatcher::retry`].
    parked: HashSet<String>,
    /// Delegation depth of Tasks created by a running delegated agent.
    depth: HashMap<String, u8>,
}

/// One per plugin. Call [`Dispatcher::scan`] after a `delegate` call, when the plugin
/// starts, and every [`SCAN_INTERVAL_SECS`] while AI is on.
#[derive(Default)]
pub struct Dispatcher {
    state: Mutex<State>,
}

pub const SCAN_INTERVAL_SECS: u64 = 60;

impl Dispatcher {
    pub fn new() -> Self {
        Self::default()
    }

    /// Remember that `task_id` was delegated from a turn at `depth` (front desk is 0).
    pub fn record_depth(&self, task_id: &str, depth: u8) {
        self.lock().depth.insert(task_id.to_string(), depth);
    }

    /// Delegation depth for a turn that runs `task_id` (a delegated Task runs at depth 1+).
    pub fn depth_of(&self, task_id: &str) -> u8 {
        self.lock().depth.get(task_id).copied().unwrap_or(0) + 1
    }

    /// Let a parked Task run again (the owner set it back to To do or asked to retry).
    pub fn retry(&self, task_id: &str) {
        self.lock().parked.remove(task_id);
    }

    pub fn is_running(&self, agent_id: &str) -> bool {
        self.lock().running.contains(agent_id)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Queued Tasks per agent: Status To do, by Priority then created order.
    pub fn queue(&self, host: &dyn Host) -> Result<Vec<TaskRecord>, HostError> {
        let parked = self.lock().parked.clone();
        let mut queued: Vec<(usize, TaskRecord)> = agent_tasks(host)?
            .into_iter()
            .filter(|t| t.column() == STATUS_TODO && !parked.contains(&t.id))
            .enumerate()
            .collect();
        queued.sort_by_key(|(order, t)| (t.priority_rank(), *order));
        Ok(queued.into_iter().map(|(_, t)| t).collect())
    }

    /// Run every queued Task. Each agent runs one Task at a time; an agent already busy
    /// in another scan is skipped this time round.
    pub fn scan(
        &self,
        host: &dyn Host,
        runner: &dyn AgentRunner,
        chat: &dyn ChatSink,
    ) -> Result<Vec<DispatchOutcome>, HostError> {
        let all_agents = agents(host)?;
        let mut outcomes = Vec::new();
        for task in self.queue(host)? {
            let Some(agent_id) = task.agent_id.clone() else {
                continue;
            };
            let Some(agent) = all_agents.iter().find(|a| a.id == agent_id) else {
                continue;
            };
            if !self.lock().running.insert(agent_id.clone()) {
                continue;
            }
            let outcome = self.run_one(host, runner, chat, agent, &task);
            self.lock().running.remove(&agent_id);
            outcomes.push(outcome?);
        }
        Ok(outcomes)
    }

    fn run_one(
        &self,
        host: &dyn Host,
        runner: &dyn AgentRunner,
        chat: &dyn ChatSink,
        agent: &AgentRecord,
        task: &TaskRecord,
    ) -> Result<DispatchOutcome, HostError> {
        let _ = agent.ensure_grantee(host);
        if !host.contributed_grantee_enabled(&agent.grantee_key())?
            || !agent.works_in(&task.space_id)
        {
            self.lock().parked.insert(task.id.clone());
            set_status(host, &task.id, STATUS_TODO)?;
            if let Some(conv) = &task.conversation_id {
                chat.post(
                    conv,
                    &agent.name,
                    "This agent's provider can't see this task.",
                    &task.id,
                );
            }
            return Ok(DispatchOutcome::Withheld {
                task_id: task.id.clone(),
            });
        }
        set_status(host, &task.id, STATUS_IN_PROGRESS)?;
        let prompt = if task.body.trim().is_empty() {
            task.title.clone()
        } else {
            format!("{}\n\n{}", task.title, task.body)
        };
        match runner.run(agent, task, &prompt) {
            Ok(out) => {
                if let Some(run_id) = &out.run_id {
                    link_run(host, run_id, &task.id);
                }
                set_status(host, &task.id, STATUS_DONE)?;
                if let Some(conv) = &task.conversation_id {
                    let text =
                        format!("Finished “{}”: {}", task.title, first_paragraph(&out.reply));
                    chat.post(conv, &agent.name, &text, &task.id);
                }
                Ok(DispatchOutcome::Done {
                    task_id: task.id.clone(),
                })
            }
            Err(error) => {
                self.lock().parked.insert(task.id.clone());
                set_status(host, &task.id, STATUS_TODO)?;
                if let Some(conv) = &task.conversation_id {
                    let text = format!("Couldn't finish “{}”: {}", task.title, error);
                    chat.post(conv, &agent.name, &text, &task.id);
                }
                Ok(DispatchOutcome::Failed {
                    task_id: task.id.clone(),
                    error,
                })
            }
        }
    }
}

fn set_status(host: &dyn Host, task_id: &str, status: &str) -> Result<(), HostError> {
    let mut props = BTreeMap::new();
    props.insert(PROP_STATUS.into(), json!(status));
    host.update_properties(task_id, props)
}

/// Add the Task to the run's **Changed objects** so the run and the Task point at each other.
fn link_run(host: &dyn Host, run_id: &str, task_id: &str) {
    let existing = host
        .query(&ObjectQuery::of_type(AGENT_RUN_TYPE).limit(2000))
        .ok()
        .and_then(|rows| rows.into_iter().find(|r| r.id == run_id))
        .map(|r| super::ids(r.properties.get("changed_objects")))
        .unwrap_or_default();
    let mut changed = existing;
    if !changed.iter().any(|id| id == task_id) {
        changed.push(task_id.to_string());
    }
    let mut props = BTreeMap::new();
    props.insert("changed_objects".into(), json!(changed));
    if let Err(e) = host.update_properties(run_id, props) {
        tracing::warn!(error = %e, run_id, "hub: run not linked to task");
    }
}

/// One paragraph of the reply, for the chat post.
pub fn first_paragraph(reply: &str) -> String {
    let para = reply
        .split("\n\n")
        .map(str::trim)
        .find(|p| !p.is_empty())
        .unwrap_or("(no reply)");
    if para.chars().count() > 600 {
        let cut: String = para.chars().take(600).collect();
        format!("{cut}…")
    } else {
        para.to_string()
    }
}

/// Runs an agent through one of its providers ([`crate::agent::AgentProvider`]). The
/// resolver picks the provider for an agent; with none set up the Task fails with a
/// plain message and goes back to To do.
pub struct ProviderRunner<F>
where
    F: Fn(&AgentRecord) -> Result<Box<dyn crate::agent::AgentProvider>, String> + Send + Sync,
{
    pub resolve: F,
}

impl<F> AgentRunner for ProviderRunner<F>
where
    F: Fn(&AgentRecord) -> Result<Box<dyn crate::agent::AgentProvider>, String> + Send + Sync,
{
    fn run(
        &self,
        agent: &AgentRecord,
        _task: &TaskRecord,
        prompt: &str,
    ) -> Result<RunOutcome, String> {
        use crate::agent::provider::{ChatMessage, ProviderEvent, ProviderRequest};
        let provider = (self.resolve)(agent)?;
        let mut messages = Vec::new();
        if !agent.system_prompt.trim().is_empty() {
            messages.push(ChatMessage {
                role: "system".into(),
                content: agent.system_prompt.clone(),
            });
        }
        messages.push(ChatMessage {
            role: "user".into(),
            content: prompt.to_string(),
        });
        let stream = provider
            .start(ProviderRequest {
                messages,
                tools: None,
            })
            .map_err(|e| e.to_string())?;
        let mut out = RunOutcome::default();
        for event in stream.collect() {
            match event {
                ProviderEvent::TextDelta(t) => out.reply.push_str(&t),
                ProviderEvent::Done { usage } => {
                    out.tokens_in = usage.input_tokens.unwrap_or(0);
                    out.tokens_out = usage.output_tokens.unwrap_or(0);
                }
                ProviderEvent::Error(e) => return Err(e),
                ProviderEvent::Cancelled => return Err("Stopped".into()),
                _ => {}
            }
        }
        Ok(out)
    }
}

/// Provider for an agent from its **Provider** (a cloud preset id) and the key saved
/// under `provider.<id>.api_key`. Model: `cloud_model_id`, else the preset's first model.
pub fn provider_from_host(
    host: &dyn Host,
    agent: &AgentRecord,
) -> Result<Box<dyn crate::agent::AgentProvider>, String> {
    use crate::agent::provider::{build_provider, ProviderConnection, ProviderRegistry};
    let entry = ProviderRegistry::entry_for_preset(&agent.provider)
        .ok_or_else(|| format!("{} has no provider set up yet.", agent.name))?;
    let api_key = host
        .secret(&format!("provider.{}.api_key", entry.id))
        .ok()
        .flatten();
    if entry.requires_api_key && api_key.is_none() {
        return Err(format!("Add an API key for {} first.", entry.display_name));
    }
    let model = agent
        .model
        .clone()
        .or_else(|| entry.default_models.first().cloned())
        .unwrap_or_default();
    build_provider(&ProviderConnection {
        entry,
        api_key,
        model,
    })
    .map_err(|e| e.to_string())
}
