//! Task dispatcher: runs delegated Tasks (`AGT.RUN.510.502.COR`).
//!
//! Each agent runs one task at a time; different agents run side by side. A task that was
//! tried is parked in memory, so a failing one isn't retried, or reported in the chat, on
//! every scan. Moving it off To do and back, or restarting Central, tries it again.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use central_plugin_sdk::{Host, HostError, ObjectQuery, ObjectSnapshot};
use serde_json::{json, Value};

use super::delegate::scoped_spaces;
use super::dispatch_loop::StopSignal;
use super::runner::{self, ConnectProvider, Job, RunControl, RunPlan};
use super::{PLUGIN_ID, TASK_AGENT_KEY, TASK_CONVERSATION_KEY, TASK_RUN_KEY, TASK_TYPE};
use crate::agent::policy::{decide, AgentScope, EffectClass, PolicyDecision};
use crate::agent::run::{AgentSafety, RunRecorder};
use crate::agt_ui::agent_safety;

const AGENT_TYPE: &str = "system/agent";
const MESSAGE_TYPE: &str = "conversation_message";
const STATUS_TODO: &str = "To do";
const STATUS_IN_PROGRESS: &str = "In progress";
const STATUS_DONE: &str = "Done";
const QUEUE_LIMIT: usize = 500;

#[derive(Debug, Clone)]
pub(super) struct QueuedTask {
    id: String,
    space_id: String,
    agent_id: String,
    title: String,
    body: String,
    conversation_id: String,
    priority: i64,
}

#[derive(Default)]
struct State {
    /// Agent id to the run it is busy with.
    running: BTreeMap<String, Running>,
    /// Tasks already tried.
    parked: BTreeSet<String>,
}

#[derive(Clone)]
struct Running {
    task_id: String,
    space_id: String,
    control: Arc<RunControl>,
}

/// Scans vault Tasks and runs one per agent at a time. Clones share their state.
#[derive(Clone)]
pub struct TaskDispatcher {
    state: Arc<Mutex<State>>,
    connect: ConnectProvider,
    safety: AgentSafety,
}

impl Default for TaskDispatcher {
    fn default() -> Self {
        Self::with_connect(runner::default_connect())
    }
}

impl TaskDispatcher {
    pub fn new() -> Self {
        Self::default()
    }

    /// Use another way to open provider connections, such as a fake one in tests.
    pub fn with_connect(connect: ConnectProvider) -> Self {
        Self {
            state: Arc::default(),
            connect,
            safety: agent_safety().clone(),
        }
    }

    /// Use another session list than the app's, so a test's Stop all stays its own.
    #[cfg(test)]
    pub(super) fn with_safety(mut self, safety: AgentSafety) -> Self {
        self.safety = safety;
        self
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Run every waiting task and return when they are finished.
    pub fn scan_now(&self, host: &dyn Host) -> Result<(), HostError> {
        let queue = self.load_queue(host)?;
        self.run_queue(host, queue, &Arc::default());
        Ok(())
    }

    /// Waiting tasks that weren't tried yet, lowest priority number first.
    pub(super) fn load_queue(&self, host: &dyn Host) -> Result<Vec<QueuedTask>, HostError> {
        let parked_before = self.state().parked.clone();
        let query = ObjectQuery::of_type(TASK_TYPE)
            .filter("status", json!(STATUS_TODO))
            .limit(QUEUE_LIMIT);
        let rows = host.query_for_plugin(PLUGIN_ID, &query)?;
        let complete = rows.len() < QUEUE_LIMIT;
        let mut tasks: Vec<QueuedTask> = rows.iter().filter_map(task_from_snapshot).collect();
        let mut st = self.state();
        if complete {
            // A parked task that left To do gets a fresh try. One parked while this query ran
            // may be missing from it, so only earlier ones count.
            st.parked
                .retain(|id| !parked_before.contains(id) || tasks.iter().any(|t| &t.id == id));
        }
        tasks.retain(|t| !st.parked.contains(&t.id) && !st.running.contains_key(&t.agent_id));
        drop(st);
        tasks.sort_by(|a, b| a.priority.cmp(&b.priority).then_with(|| a.id.cmp(&b.id)));
        Ok(tasks)
    }

    pub(super) fn run_queue(
        &self,
        host: &dyn Host,
        queue: Vec<QueuedTask>,
        stop: &Arc<StopSignal>,
    ) {
        let mut by_agent: BTreeMap<String, Vec<QueuedTask>> = BTreeMap::new();
        for task in queue {
            by_agent
                .entry(task.agent_id.clone())
                .or_default()
                .push(task);
        }
        thread::scope(|scope| {
            for tasks in by_agent.into_values() {
                scope.spawn(move || {
                    for task in tasks {
                        if let Err(e) = self.run_one(host, &task, stop) {
                            tracing::warn!(task = %task.id, "agent task: {e}");
                        }
                    }
                });
            }
        });
    }

    /// Reserve the agent for this task, unless it is busy, the task was tried, or the scan
    /// was stopped.
    fn claim(&self, task: &QueuedTask, stop: &StopSignal) -> Option<Claim<'_>> {
        let mut st = self.state();
        if stop.is_stopped()
            || st.parked.contains(&task.id)
            || st.running.contains_key(&task.agent_id)
        {
            return None;
        }
        let control = Arc::new(RunControl::new());
        st.running.insert(
            task.agent_id.clone(),
            Running {
                task_id: task.id.clone(),
                space_id: task.space_id.clone(),
                control: control.clone(),
            },
        );
        Some(Claim {
            dispatcher: self,
            agent_id: task.agent_id.clone(),
            control,
        })
    }

    fn park(&self, task_id: &str) {
        self.state().parked.insert(task_id.to_string());
    }

    /// Stop every run and drop its result. With a host, their tasks go back to To do now.
    pub(super) fn abort_all(&self, host: Option<&dyn Host>) {
        let running: Vec<Running> = self.state().running.values().cloned().collect();
        for run in running {
            if run.control.abort() {
                if let Some(host) = host {
                    back_to_todo(host, &run.space_id, &run.task_id);
                }
            }
        }
    }

    fn run_one(
        &self,
        host: &dyn Host,
        queued: &QueuedTask,
        stop: &StopSignal,
    ) -> Result<(), HostError> {
        let Some(claim) = self.claim(queued, stop) else {
            return Ok(());
        };
        // The queue may be minutes old: read the task again now that the agent is ours.
        let current = find_task(host, &queued.space_id, &queued.id, STATUS_TODO)?
            .as_ref()
            .and_then(task_from_snapshot)
            .filter(|t| t.agent_id == queued.agent_id);
        let Some(task) = current else {
            return Ok(());
        };
        let agent = find_agent(host, &task.agent_id)?;
        let author = agent.as_ref().map_or("Central", |a| a.title.as_str());
        let (agent, plan) = match check_task(host, &task, agent.as_ref())? {
            Ok(ready) => ready,
            Err(_) if claim.control.is_aborted() => return Ok(()),
            Err(message) => {
                self.park(&task.id);
                return post_to_conversation(host, &task, author, &message);
            }
        };

        if !claim.control.begin() {
            return Ok(());
        }
        set_status(host, &task.id, STATUS_IN_PROGRESS)?;
        let prompt = if task.body.is_empty() {
            task.title.clone()
        } else {
            format!("{}\n\n{}", task.title, task.body)
        };
        let session_id = format!("delegate-{}-{}", task.agent_id, task.id);
        let job = Job {
            session_id: &session_id,
            space_id: &task.space_id,
            conversation_id: &task.conversation_id,
            prompt: &prompt,
            history: &[],
        };
        let attempt = runner::run(
            host,
            agent,
            &job,
            &plan,
            &self.connect,
            &self.safety,
            &claim.control,
        );
        if !claim.control.finish() {
            back_to_todo(host, &task.space_id, &task.id);
            return Ok(());
        }
        // Whatever happens to the writes below, this task isn't run again by itself.
        self.park(&task.id);
        let run_id = attempt.recorder.and_then(|r| save_run(host, &r));
        let message = match attempt.result {
            Ok(summary) => {
                if let Err(e) = mark_done(host, &task, run_id) {
                    tracing::warn!(task = %task.id, "agent task not marked Done: {e}");
                }
                format!("{summary}\n\nTask: {}", task.title)
            }
            Err(message) => {
                back_to_todo(host, &task.space_id, &task.id);
                message
            }
        };
        post_to_conversation(host, &task, &agent.title, &message)
    }

    /// Run a scheduled or triggered prompt, or a question from the phone (#145). Returns the
    /// Agent run's id, or `None` when the agent is gone or switched off.
    pub fn run_scheduled(
        &self,
        host: &dyn Host,
        space_id: &str,
        agent_id: &str,
        prompt: &str,
    ) -> Result<Option<String>, HostError> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let Some(agent) = find_agent(host, agent_id)? else {
            return Ok(None);
        };
        let plan = runner::plan_for(&agent).map_err(HostError::Backend)?;
        if !host.contributed_grantee_enabled(&runner::grantee_key(agent_id))? {
            return Ok(None);
        }
        let session_id = format!(
            "schedule-{agent_id}-{}",
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let job = Job {
            session_id: &session_id,
            space_id,
            conversation_id: "",
            prompt,
            history: &[],
        };
        let control = Arc::new(RunControl::new());
        let attempt = runner::run(
            host,
            &agent,
            &job,
            &plan,
            &self.connect,
            &self.safety,
            &control,
        );
        let run_id = attempt.recorder.and_then(|r| save_run(host, &r));
        attempt.result.map_err(HostError::Backend)?;
        Ok(run_id)
    }
}

/// Holds an agent for one task; dropping it frees the agent.
struct Claim<'a> {
    dispatcher: &'a TaskDispatcher,
    agent_id: String,
    control: Arc<RunControl>,
}

impl Drop for Claim<'_> {
    fn drop(&mut self) {
        self.dispatcher.state().running.remove(&self.agent_id);
    }
}

/// Everything that must hold before the task leaves Central, or the message saying why not.
fn check_task<'a>(
    host: &dyn Host,
    task: &QueuedTask,
    agent: Option<&'a ObjectSnapshot>,
) -> Result<Result<(&'a ObjectSnapshot, RunPlan), String>, HostError> {
    let Some(agent) = agent else {
        return Ok(Err("The agent for this task no longer exists.".into()));
    };
    let plan = match runner::plan_for(agent) {
        Ok(plan) => plan,
        Err(message) => return Ok(Err(message)),
    };
    let scope = AgentScope::new(scoped_spaces(agent));
    let read = decide(
        &scope,
        "run_task",
        Some(EffectClass::Read),
        Some(&task.space_id),
    );
    if read != PolicyDecision::Allow {
        return Ok(Err(format!(
            "{} isn't allowed in this task's Space.",
            agent.title
        )));
    }
    if !host.contributed_grantee_enabled(&runner::grantee_key(&agent.id))? {
        return Ok(Err("This agent's provider can't see this task.".into()));
    }
    Ok(Ok((agent, plan)))
}

fn task_from_snapshot(snap: &ObjectSnapshot) -> Option<QueuedTask> {
    let text = |key: &str| {
        snap.properties
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    };
    let agent_id = text(TASK_AGENT_KEY);
    if text("status") != STATUS_TODO || agent_id.is_empty() {
        return None;
    }
    Some(QueuedTask {
        id: snap.id.clone(),
        space_id: snap.space_id.clone(),
        agent_id,
        title: snap.title.clone(),
        body: text("description"),
        conversation_id: text(TASK_CONVERSATION_KEY),
        // The vault stores numbers as floats.
        priority: snap
            .properties
            .get("priority")
            .and_then(Value::as_f64)
            .unwrap_or(0.0) as i64,
    })
}

pub(super) fn find_agent(
    host: &dyn Host,
    agent_id: &str,
) -> Result<Option<ObjectSnapshot>, HostError> {
    let agents = host.query(&ObjectQuery::of_type(AGENT_TYPE))?;
    Ok(agents.into_iter().find(|a| a.id == agent_id))
}

/// The task as it is now, if it still has `status`.
fn find_task(
    host: &dyn Host,
    space_id: &str,
    task_id: &str,
    status: &str,
) -> Result<Option<ObjectSnapshot>, HostError> {
    let query = ObjectQuery::of_type(TASK_TYPE)
        .in_space(space_id)
        .filter("status", json!(status));
    let rows = host.query_for_plugin(PLUGIN_ID, &query)?;
    Ok(rows.into_iter().find(|t| {
        t.id == task_id && t.properties.get("status").and_then(Value::as_str) == Some(status)
    }))
}

fn set_status(host: &dyn Host, task_id: &str, status: &str) -> Result<(), HostError> {
    host.update_properties(task_id, [("status".to_string(), json!(status))].into())
}

fn mark_done(host: &dyn Host, task: &QueuedTask, run_id: Option<String>) -> Result<(), HostError> {
    let mut props = BTreeMap::new();
    // The owner may have moved the task meanwhile; that choice stays.
    if find_task(host, &task.space_id, &task.id, STATUS_IN_PROGRESS)?.is_some() {
        props.insert("status".to_string(), json!(STATUS_DONE));
    }
    if let Some(run_id) = run_id {
        props.insert(TASK_RUN_KEY.to_string(), json!(run_id));
    }
    if props.is_empty() {
        return Ok(());
    }
    host.update_properties(&task.id, props)
}

/// Undo In progress, unless someone moved the task meanwhile.
fn back_to_todo(host: &dyn Host, space_id: &str, task_id: &str) {
    let result = find_task(host, space_id, task_id, STATUS_IN_PROGRESS).and_then(|t| match t {
        Some(_) => set_status(host, task_id, STATUS_TODO),
        None => Ok(()),
    });
    if let Err(e) = result {
        tracing::warn!(task = %task_id, "agent task not put back to To do: {e}");
    }
}

/// Save the Agent run. Failing to save it doesn't fail work that is already done.
pub(super) fn save_run(host: &dyn Host, recorder: &RunRecorder) -> Option<String> {
    recorder
        .save(host)
        .map_err(|e| tracing::warn!("agent run not saved: {e}"))
        .ok()
        .filter(|id| !id.is_empty())
}

/// Add a message to the chat the task came from, in the task's own Space.
fn post_to_conversation(
    host: &dyn Host,
    task: &QueuedTask,
    author: &str,
    text: &str,
) -> Result<(), HostError> {
    if task.conversation_id.is_empty() {
        return Ok(());
    }
    post_message(host, &task.space_id, &task.conversation_id, author, text)
}

/// The chat orders its messages, and counts unread ones, by this running number.
pub(super) fn posted_at(message: &ObjectSnapshot) -> f64 {
    message
        .properties
        .get("posted_at")
        .and_then(Value::as_f64)
        .unwrap_or(0.0)
}

pub(super) fn conversation_messages(
    host: &dyn Host,
    space_id: &str,
    conversation_id: &str,
) -> Result<Vec<ObjectSnapshot>, HostError> {
    host.query(
        &ObjectQuery::of_type(MESSAGE_TYPE)
            .in_space(space_id)
            .filter("conversation_id", json!(conversation_id)),
    )
}

pub(super) fn post_message(
    host: &dyn Host,
    space_id: &str,
    conversation_id: &str,
    author: &str,
    text: &str,
) -> Result<(), HostError> {
    let last = conversation_messages(host, space_id, conversation_id)?
        .iter()
        .map(posted_at)
        .fold(0.0, f64::max);
    let title: String = text.chars().take(120).collect();
    let props = BTreeMap::from([
        ("title".to_string(), json!(title)),
        ("conversation_id".to_string(), json!(conversation_id)),
        ("author".to_string(), json!(author)),
        ("body".to_string(), json!(text)),
        ("posted_at".to_string(), json!(last + 1.0)),
    ]);
    host.create_object(space_id, MESSAGE_TYPE, props)
        .map(|_| ())
}
