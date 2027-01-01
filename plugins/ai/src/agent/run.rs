//! Agent runs, approvals and Stop all (`AGT.RUN.510.401.COR`, `AGT.CMD.210.205.DSK`,
//! `AGT.CMD.210.208.DSK`, `AGT.CMD.110.201.DSK`; CNTRL-F-015 / #141).
//!
//! - [`RunRecorder`] collects one turn's tool calls, changes, approvals and usage, and saves
//!   an **Agent run** object when the turn wrote, tried an outside call or asked for approval.
//! - [`undo_run`] reverts a run's writes in reverse order and bins the objects it created.
//! - [`ApprovalQueue`] holds calls waiting on the owner (the **Waiting on you** list).
//! - [`SessionRegistry::stop_all`] cancels every session, declines every pending approval
//!   and marks open runs `Stopped`.
//! - [`gate_call`] is the one entry point the tool loop, ACP (#142) and delegation (#143)
//!   call before every tool call.

use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use central_plugin_sdk::{Host, HostError, ObjectQuery, ObjectSnapshot};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::policy::{decide, effective, AgentScope, EffectClass, PolicyDecision};

/// Pack type key of an Agent run.
pub const AGENT_RUN_TYPE: &str = "system/agent_run";

/// Property keys on an Agent run, in display order. Tool calls and Approvals are private.
pub const AGENT_RUN_PROPERTY_KEYS: [&str; 10] = [
    "run_agent",
    "run_provider",
    "provider_grantee",
    "run_model",
    "run_status",
    "tool_calls",
    "changed_objects",
    "approvals",
    "tokens_used",
    "run_conversation",
];

/// What Undo says when the run's provider has been switched off on Privacy & sharing.
pub const PROVIDER_OFF_MESSAGE: &str = "Turn the provider back on to undo";

/// Run status values (Select on Agent run).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RunStatus {
    Running,
    Waiting,
    Done,
    Declined,
    Stopped,
    Failed,
    Undone,
}

impl RunStatus {
    pub const ALL: [RunStatus; 7] = [
        Self::Running,
        Self::Waiting,
        Self::Done,
        Self::Declined,
        Self::Stopped,
        Self::Failed,
        Self::Undone,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Running => "Running",
            Self::Waiting => "Waiting",
            Self::Done => "Done",
            Self::Declined => "Declined",
            Self::Stopped => "Stopped",
            Self::Failed => "Failed",
            Self::Undone => "Undone",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.as_str() == s)
    }
}

/// The owner's answer on an approval card. There is no "always allow".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApprovalAnswer {
    AllowOnce,
    Declined,
    /// Declined by Stop all.
    Stopped,
}

impl ApprovalAnswer {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AllowOnce => "Allowed once",
            Self::Declined => "Declined",
            Self::Stopped => "Stopped",
        }
    }
}

/// One change a tool call made, kept so Undo can revert it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ChangeRecord {
    Created {
        object_id: String,
    },
    Updated {
        object_id: String,
        key: String,
        prior: Value,
    },
    /// Left Central; can't be undone.
    Outside,
}

/// One tool call on a run (stored in the private **Tool calls** property).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolCallRecord {
    pub tool: String,
    pub effect: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// Arguments with credentials removed.
    pub arguments: Value,
    pub decision: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub changes: Vec<ChangeRecord>,
}

/// One approval on a run (stored in the private **Approvals** property).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApprovalRecord {
    pub tool: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    pub answer: String,
    pub time: String,
}

/// Who ran the turn.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunContext {
    pub agent_id: String,
    pub agent_name: String,
    pub space_id: String,
    /// Provider connector object id (Provider property).
    pub provider_id: String,
    /// The provider's grantee key on Privacy & sharing.
    pub provider_grantee: String,
    pub model: String,
    pub conversation_id: Option<String>,
}

const SECRET_KEYS: [&str; 8] = [
    "api_key",
    "apikey",
    "authorization",
    "bearer",
    "password",
    "secret",
    "token",
    "credential",
];

/// Arguments as they may be stored: any key that looks like a credential is replaced.
pub fn redact_arguments(args: &Value) -> Value {
    match args {
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(k, v)| {
                    let lower = k.to_ascii_lowercase();
                    if SECRET_KEYS.iter().any(|s| lower.contains(s)) {
                        (k.clone(), Value::String("[removed]".into()))
                    } else {
                        (k.clone(), redact_arguments(v))
                    }
                })
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(redact_arguments).collect()),
        other => other.clone(),
    }
}

fn now() -> String {
    chrono::Utc::now().to_rfc3339()
}

/// Collects one turn. Call [`RunRecorder::finish`] at the end of the turn.
#[derive(Debug, Clone)]
pub struct RunRecorder {
    pub ctx: RunContext,
    pub calls: Vec<ToolCallRecord>,
    pub approvals: Vec<ApprovalRecord>,
    pub tokens_used: u64,
    pub status: RunStatus,
}

impl RunRecorder {
    pub fn new(ctx: RunContext) -> Self {
        Self {
            ctx,
            calls: Vec::new(),
            approvals: Vec::new(),
            tokens_used: 0,
            status: RunStatus::Running,
        }
    }

    /// Record a call and return its index, so changes can be attached to it.
    pub fn record_call(
        &mut self,
        tool: &str,
        effect: Option<EffectClass>,
        target: Option<&str>,
        args: &Value,
        decision: PolicyDecision,
    ) -> usize {
        let effect = effective(effect);
        let mut changes = Vec::new();
        if decision == PolicyDecision::Allow && is_outside(effect) {
            changes.push(ChangeRecord::Outside);
        }
        self.calls.push(ToolCallRecord {
            tool: tool.to_string(),
            effect: effect.as_str().to_string(),
            target: target.map(str::to_string),
            arguments: redact_arguments(args),
            decision: format!("{decision:?}").to_ascii_lowercase(),
            changes,
        });
        self.calls.len() - 1
    }

    pub fn record_created(&mut self, call: usize, object_id: &str) {
        if let Some(c) = self.calls.get_mut(call) {
            c.changes.push(ChangeRecord::Created {
                object_id: object_id.to_string(),
            });
        }
    }

    pub fn record_updated(&mut self, call: usize, object_id: &str, key: &str, prior: Value) {
        if let Some(c) = self.calls.get_mut(call) {
            c.changes.push(ChangeRecord::Updated {
                object_id: object_id.to_string(),
                key: key.to_string(),
                prior,
            });
        }
    }

    pub fn record_approval(&mut self, tool: &str, target: Option<&str>, answer: ApprovalAnswer) {
        self.approvals.push(ApprovalRecord {
            tool: tool.to_string(),
            target: target.map(str::to_string),
            answer: answer.as_str().to_string(),
            time: now(),
        });
        match answer {
            ApprovalAnswer::Declined => self.status = RunStatus::Declined,
            ApprovalAnswer::Stopped => self.status = RunStatus::Stopped,
            ApprovalAnswer::AllowOnce => {}
        }
    }

    pub fn add_tokens(&mut self, n: u64) {
        self.tokens_used += n;
    }

    /// Objects the run changed or created, in order, without repeats.
    pub fn changed_objects(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for change in self.calls.iter().flat_map(|c| &c.changes) {
            let id = match change {
                ChangeRecord::Created { object_id } | ChangeRecord::Updated { object_id, .. } => {
                    object_id
                }
                ChangeRecord::Outside => continue,
            };
            if !out.contains(id) {
                out.push(id.clone());
            }
        }
        out
    }

    /// A run is kept when the turn wrote, tried an outside call or asked for approval.
    pub fn needs_run(&self) -> bool {
        !self.approvals.is_empty()
            || self
                .calls
                .iter()
                .any(|c| !c.changes.is_empty() || c.effect != EffectClass::Read.as_str())
    }

    /// Properties of the Agent run object.
    pub fn properties(&self, status: RunStatus) -> BTreeMap<String, Value> {
        let mut p = BTreeMap::new();
        p.insert(
            "title".into(),
            json!(format!("{} run", self.ctx.agent_name)),
        );
        p.insert("run_agent".into(), json!(self.ctx.agent_id));
        p.insert("run_provider".into(), json!(self.ctx.provider_id));
        p.insert("provider_grantee".into(), json!(self.ctx.provider_grantee));
        p.insert("run_model".into(), json!(self.ctx.model));
        p.insert("run_status".into(), json!(status.as_str()));
        p.insert(
            "tool_calls".into(),
            serde_json::to_value(&self.calls).unwrap_or(Value::Null),
        );
        p.insert("changed_objects".into(), json!(self.changed_objects()));
        p.insert(
            "approvals".into(),
            serde_json::to_value(&self.approvals).unwrap_or(Value::Null),
        );
        p.insert("tokens_used".into(), json!(self.tokens_used));
        if let Some(c) = &self.ctx.conversation_id {
            p.insert("run_conversation".into(), json!(c));
        }
        p
    }

    /// Save the Agent run if the turn needs one. Returns its object id.
    pub fn finish(&mut self, host: &dyn Host) -> Result<Option<String>, HostError> {
        if self.status == RunStatus::Running || self.status == RunStatus::Waiting {
            self.status = RunStatus::Done;
        }
        if !self.needs_run() {
            return Ok(None);
        }
        self.save(host).map(Some)
    }

    /// Save the Agent run even when the turn made no tool call: background runs always leave
    /// one, with their status and tokens.
    pub fn save(&self, host: &dyn Host) -> Result<String, HostError> {
        host.create_object(
            &self.ctx.space_id,
            AGENT_RUN_TYPE,
            self.properties(self.status),
        )
    }
}

fn is_outside(effect: EffectClass) -> bool {
    !matches!(effect, EffectClass::Read | EffectClass::Write)
}

/// What [`undo_run`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UndoOutcome {
    /// Writes reverted and created objects binned. `outside` counts calls that left Central
    /// and can't be undone.
    Undone {
        restored: usize,
        binned: usize,
        outside: usize,
    },
    /// The provider's grantee is switched off; nothing changed.
    ProviderOff,
    AlreadyUndone,
}

impl UndoOutcome {
    pub fn message(&self) -> String {
        match self {
            Self::Undone { outside, .. } if *outside > 0 => {
                format!("Undone. {outside} outside action(s) can't be undone.")
            }
            Self::Undone { .. } => "Undone.".into(),
            Self::ProviderOff => PROVIDER_OFF_MESSAGE.into(),
            Self::AlreadyUndone => "This run was already undone.".into(),
        }
    }
}

/// Read an Agent run by id.
pub fn find_run(host: &dyn Host, run_id: &str) -> Result<ObjectSnapshot, HostError> {
    host.query(&ObjectQuery::of_type(AGENT_RUN_TYPE).limit(5000))?
        .into_iter()
        .find(|o| o.id == run_id)
        .ok_or_else(|| HostError::NotFound(run_id.to_string()))
}

/// Tool calls stored on a run.
pub fn run_tool_calls(run: &ObjectSnapshot) -> Vec<ToolCallRecord> {
    run.properties
        .get("tool_calls")
        .map(parse_structured)
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

/// Approvals stored on a run.
pub fn run_approvals(run: &ObjectSnapshot) -> Vec<ApprovalRecord> {
    run.properties
        .get("approvals")
        .map(parse_structured)
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

/// Structured values come back as JSON, or as JSON text from hosts that store text.
fn parse_structured(v: &Value) -> Value {
    match v {
        Value::String(s) => serde_json::from_str(s).unwrap_or(Value::Null),
        other => other.clone(),
    }
}

/// Undo a run: restore prior values newest first and bin the objects it created. Runs as
/// the provider's grantee: with that grantee switched off, nothing changes.
pub fn undo_run(host: &dyn Host, run_id: &str) -> Result<UndoOutcome, HostError> {
    let run = find_run(host, run_id)?;
    if run.properties.get("run_status").and_then(Value::as_str) == Some("Undone") {
        return Ok(UndoOutcome::AlreadyUndone);
    }
    let grantee = run
        .properties
        .get("provider_grantee")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !grantee.is_empty() && !host.contributed_grantee_enabled(grantee)? {
        return Ok(UndoOutcome::ProviderOff);
    }
    let calls = run_tool_calls(&run);
    let (mut restored, mut binned, mut outside) = (0, 0, 0);
    for change in calls.iter().rev().flat_map(|c| c.changes.iter().rev()) {
        match change {
            ChangeRecord::Updated {
                object_id,
                key,
                prior,
            } => {
                let mut props = BTreeMap::new();
                props.insert(key.clone(), prior.clone());
                host.update_properties(object_id, props)?;
                restored += 1;
            }
            ChangeRecord::Created { object_id } => {
                host.move_to_bin(object_id)?;
                binned += 1;
            }
            ChangeRecord::Outside => outside += 1,
        }
    }
    let mut status = BTreeMap::new();
    status.insert("run_status".to_string(), json!(RunStatus::Undone.as_str()));
    host.update_properties(run_id, status)?;
    Ok(UndoOutcome::Undone {
        restored,
        binned,
        outside,
    })
}

/// A call waiting on the owner (one row of Waiting on you, one approval card).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingApproval {
    pub id: u64,
    pub session_id: String,
    pub agent_name: String,
    pub tool: String,
    pub target: Option<String>,
    /// Plain summary of the arguments, credentials removed.
    pub summary: String,
    pub requested_at: String,
}

#[derive(Default)]
struct QueueState {
    pending: Vec<PendingApproval>,
    answers: HashMap<u64, ApprovalAnswer>,
}

/// Calls waiting on the owner. A pending approval waits until answered or Stop all.
#[derive(Default)]
pub struct ApprovalQueue {
    state: Mutex<QueueState>,
    changed: Condvar,
    next: AtomicU64,
}

impl ApprovalQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn request(
        &self,
        session_id: &str,
        agent_name: &str,
        tool: &str,
        target: Option<&str>,
        args: &Value,
    ) -> u64 {
        let id = self.next.fetch_add(1, Ordering::SeqCst) + 1;
        let summary = summarize(&redact_arguments(args));
        let mut st = self.state.lock().expect("approval queue");
        st.pending.push(PendingApproval {
            id,
            session_id: session_id.to_string(),
            agent_name: agent_name.to_string(),
            tool: tool.to_string(),
            target: target.map(str::to_string),
            summary,
            requested_at: now(),
        });
        drop(st);
        self.changed.notify_all();
        id
    }

    /// The Waiting on you list, oldest first.
    pub fn pending(&self) -> Vec<PendingApproval> {
        self.state.lock().expect("approval queue").pending.clone()
    }

    /// Answer one card. Returns false if it was no longer pending.
    pub fn answer(&self, id: u64, answer: ApprovalAnswer) -> bool {
        let mut st = self.state.lock().expect("approval queue");
        let before = st.pending.len();
        st.pending.retain(|p| p.id != id);
        if st.pending.len() == before {
            return false;
        }
        st.answers.insert(id, answer);
        drop(st);
        self.changed.notify_all();
        true
    }

    /// Decline every pending card with [`ApprovalAnswer::Stopped`]; returns how many.
    pub fn decline_all(&self) -> usize {
        let mut st = self.state.lock().expect("approval queue");
        let ids: Vec<u64> = st.pending.drain(..).map(|p| p.id).collect();
        for id in &ids {
            st.answers.insert(*id, ApprovalAnswer::Stopped);
        }
        drop(st);
        self.changed.notify_all();
        ids.len()
    }

    /// Block until the card is answered. `timeout` is for tests; `None` waits for ever.
    pub fn wait(&self, id: u64, timeout: Option<Duration>) -> Option<ApprovalAnswer> {
        let mut st = self.state.lock().expect("approval queue");
        let deadline = timeout.map(|t| std::time::Instant::now() + t);
        loop {
            if let Some(a) = st.answers.remove(&id) {
                return Some(a);
            }
            match deadline {
                None => st = self.changed.wait(st).expect("approval queue"),
                Some(d) => {
                    let left = d.saturating_duration_since(std::time::Instant::now());
                    if left.is_zero() {
                        return None;
                    }
                    st = self
                        .changed
                        .wait_timeout(st, left)
                        .expect("approval queue")
                        .0;
                }
            }
        }
    }
}

fn summarize(args: &Value) -> String {
    match args {
        Value::Object(map) if !map.is_empty() => map
            .iter()
            .map(|(k, v)| {
                let v = match v {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                let v: String = v.chars().take(80).collect();
                format!("{k}: {v}")
            })
            .collect::<Vec<_>>()
            .join(" · "),
        Value::Object(_) | Value::Null => "no arguments".into(),
        other => other.to_string().chars().take(160).collect(),
    }
}

type Cancel = Box<dyn Fn() + Send + Sync>;

struct SessionEntry {
    agent_name: String,
    cancel: Cancel,
    stopped: bool,
}

/// What Stop all did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StopReport {
    pub cancelled: usize,
    pub declined: usize,
}

/// Running agent sessions, so Stop all can reach every one.
#[derive(Default)]
pub struct SessionRegistry {
    sessions: Mutex<BTreeMap<String, SessionEntry>>,
}

impl SessionRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a running session with its cancel hook (`AgentProvider::cancel`; #142 adds
    /// ACP `session/cancel` and child kills).
    pub fn register(&self, session_id: &str, agent_name: &str, cancel: Cancel) {
        self.sessions.lock().expect("sessions").insert(
            session_id.to_string(),
            SessionEntry {
                agent_name: agent_name.to_string(),
                cancel,
                stopped: false,
            },
        );
    }

    pub fn unregister(&self, session_id: &str) {
        self.sessions.lock().expect("sessions").remove(session_id);
    }

    /// `(session id, agent name)` of every running session.
    pub fn running(&self) -> Vec<(String, String)> {
        self.sessions
            .lock()
            .expect("sessions")
            .iter()
            .filter(|(_, e)| !e.stopped)
            .map(|(id, e)| (id.clone(), e.agent_name.clone()))
            .collect()
    }

    /// True once Stop all reached this session; the tool loop starts no call after that.
    pub fn is_stopped(&self, session_id: &str) -> bool {
        self.sessions
            .lock()
            .expect("sessions")
            .get(session_id)
            .is_some_and(|e| e.stopped)
    }

    /// Stop all (`AGT.CMD.110.201.DSK`): cancel every session and decline every pending
    /// approval. Each session's run is marked `Stopped` by its turn when it sees
    /// [`Self::is_stopped`] or a `Stopped` answer.
    pub fn stop_all(&self, queue: &ApprovalQueue) -> StopReport {
        let mut cancelled = 0;
        {
            let mut sessions = self.sessions.lock().expect("sessions");
            for entry in sessions.values_mut().filter(|e| !e.stopped) {
                entry.stopped = true;
                (entry.cancel)();
                cancelled += 1;
            }
        }
        let declined = queue.decline_all();
        StopReport {
            cancelled,
            declined,
        }
    }
}

/// What the tool loop does with a call after the gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateOutcome {
    /// Run the tool now (the call index on the recorder, for attaching changes).
    Run { call: usize },
    /// Don't run it; send this refusal to the model.
    Refused(String),
}

/// Shared state the gate needs: one per app.
#[derive(Default, Clone)]
pub struct AgentSafety {
    pub approvals: Arc<ApprovalQueue>,
    pub sessions: Arc<SessionRegistry>,
}

impl AgentSafety {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn stop_all(&self) -> StopReport {
        self.sessions.stop_all(&self.approvals)
    }
}

/// One tool call through the policy gate. Blocks while an approval card waits.
#[allow(clippy::too_many_arguments)]
pub fn gate_call(
    safety: &AgentSafety,
    scope: &AgentScope,
    recorder: &mut RunRecorder,
    session_id: &str,
    tool: &str,
    effect: Option<EffectClass>,
    space: Option<&str>,
    target: Option<&str>,
    args: &Value,
    wait: Option<Duration>,
) -> GateOutcome {
    if safety.sessions.is_stopped(session_id) {
        recorder.status = RunStatus::Stopped;
        return GateOutcome::Refused("Stopped by the owner.".into());
    }
    match decide(scope, tool, effect, space) {
        PolicyDecision::Allow => GateOutcome::Run {
            call: recorder.record_call(tool, effect, target, args, PolicyDecision::Allow),
        },
        PolicyDecision::Never => {
            recorder.record_call(tool, effect, target, args, PolicyDecision::Never);
            GateOutcome::Refused(format!("{tool} is not allowed for this agent."))
        }
        PolicyDecision::Ask => {
            recorder.status = RunStatus::Waiting;
            let id =
                safety
                    .approvals
                    .request(session_id, &recorder.ctx.agent_name, tool, target, args);
            let answer = safety
                .approvals
                .wait(id, wait)
                .unwrap_or(ApprovalAnswer::Stopped);
            recorder.record_approval(tool, target, answer);
            match answer {
                ApprovalAnswer::AllowOnce if !safety.sessions.is_stopped(session_id) => {
                    recorder.status = RunStatus::Running;
                    GateOutcome::Run {
                        call: recorder.record_call(
                            tool,
                            effect,
                            target,
                            args,
                            PolicyDecision::Allow,
                        ),
                    }
                }
                ApprovalAnswer::AllowOnce | ApprovalAnswer::Stopped => {
                    recorder.status = RunStatus::Stopped;
                    recorder.record_call(tool, effect, target, args, PolicyDecision::Never);
                    GateOutcome::Refused("Stopped by the owner.".into())
                }
                ApprovalAnswer::Declined => {
                    recorder.record_call(tool, effect, target, args, PolicyDecision::Never);
                    GateOutcome::Refused(format!("The owner declined {tool}."))
                }
            }
        }
    }
}
