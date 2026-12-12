//! Task dispatcher: runs delegated Tasks (`PLG.AIX.510.502.COR`).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use central_plugin_sdk::{Host, HostError, ObjectQuery, ObjectSnapshot};
use serde_json::{json, Value};

use super::{PLUGIN_ID, TASK_AGENT_KEY, TASK_CONVERSATION_KEY, TASK_RUN_KEY, TASK_TYPE};
use crate::agent::oneshot::OneShotCli;
use crate::agent::provider::{AgentProvider, ChatMessage, ProviderRequest};
use crate::agent::run::{RunContext, RunRecorder};
use crate::agt_ui::agent_safety;

const STATUS_TODO: &str = "To do";
const STATUS_IN_PROGRESS: &str = "In progress";
const STATUS_DONE: &str = "Done";

#[derive(Debug, Clone)]
struct QueuedTask {
    id: String,
    space_id: String,
    agent_id: String,
    title: String,
    body: String,
    conversation_id: String,
    priority: i64,
}

/// Scans vault Tasks and runs one per agent at a time.
#[derive(Clone, Default)]
pub struct TaskDispatcher {
    running_agent: Arc<Mutex<BTreeMap<String, bool>>>,
}

impl TaskDispatcher {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn scan_now(&self, host: &dyn Host) -> Result<(), HostError> {
        let mut tasks = self.load_queue(host)?;
        tasks.sort_by(|a, b| a.priority.cmp(&b.priority).then_with(|| a.id.cmp(&b.id)));
        for task in tasks {
            self.run_one(host, task)?;
        }
        Ok(())
    }

    fn load_queue(&self, host: &dyn Host) -> Result<Vec<QueuedTask>, HostError> {
        let rows = host.query_for_plugin(PLUGIN_ID, &ObjectQuery::of_type(TASK_TYPE).limit(500))?;
        Ok(rows
            .into_iter()
            .filter_map(|snap| task_from_snapshot(&snap))
            .filter(|t| {
                !self
                    .running_agent
                    .lock()
                    .expect("dispatcher")
                    .get(&t.agent_id)
                    .copied()
                    .unwrap_or(false)
            })
            .collect())
    }

    fn run_one(&self, host: &dyn Host, task: QueuedTask) -> Result<(), HostError> {
        {
            let mut st = self.running_agent.lock().expect("dispatcher");
            if st.get(&task.agent_id).copied().unwrap_or(false) {
                return Ok(());
            }
            st.insert(task.agent_id.clone(), true);
        }
        let outcome = self.execute_task(host, &task);
        self.running_agent
            .lock()
            .expect("dispatcher")
            .insert(task.agent_id.clone(), false);
        outcome
    }

    fn execute_task(&self, host: &dyn Host, task: &QueuedTask) -> Result<(), HostError> {
        let grantee = format!("ai:{}", task.agent_id);
        if !host.contributed_grantee_enabled(&grantee)? {
            set_status(host, &task.id, STATUS_TODO)?;
            post_to_conversation(
                host,
                &task.conversation_id,
                "This agent's provider can't see this task.",
            )?;
            return Ok(());
        }
        set_status(host, &task.id, STATUS_IN_PROGRESS)?;
        let safety = agent_safety();
        let session_id = format!("delegate-{}-{}", task.agent_id, task.id);
        let cancel = Arc::new(Mutex::new(false));
        let cancel_flag = cancel.clone();
        safety.sessions.register(
            &session_id,
            &task.agent_id,
            Box::new(move || {
                *cancel_flag.lock().expect("cancel") = true;
            }),
        );
        let prompt = if task.body.is_empty() {
            task.title.clone()
        } else {
            format!("{}\n\n{}", task.title, task.body)
        };
        let run_result = run_agent_prompt(host, task, &prompt);
        safety.sessions.unregister(&session_id);
        match run_result {
            Ok((summary, run_id)) => {
                set_status(host, &task.id, STATUS_DONE)?;
                if let Some(run_id) = run_id {
                    link_run(host, &task.id, &run_id)?;
                }
                let msg = format!("{summary}\n\nTask: {}", task.title);
                post_to_conversation(host, &task.conversation_id, &msg)?;
            }
            Err(err) => {
                set_status(host, &task.id, STATUS_TODO)?;
                post_to_conversation(host, &task.conversation_id, &err)?;
            }
        }
        Ok(())
    }
}

fn task_from_snapshot(snap: &ObjectSnapshot) -> Option<QueuedTask> {
    let status = snap
        .properties
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if status != STATUS_TODO {
        return None;
    }
    let agent_id = snap
        .properties
        .get(TASK_AGENT_KEY)
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())?;
    let conversation_id = snap
        .properties
        .get(TASK_CONVERSATION_KEY)
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let body = snap
        .properties
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let priority = snap
        .properties
        .get("priority")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    Some(QueuedTask {
        id: snap.id.clone(),
        space_id: snap.space_id.clone(),
        agent_id: agent_id.to_string(),
        title: snap.title.clone(),
        body,
        conversation_id,
        priority,
    })
}

fn set_status(host: &dyn Host, task_id: &str, status: &str) -> Result<(), HostError> {
    let mut props = BTreeMap::new();
    props.insert("status".into(), json!(status));
    host.update_properties(task_id, props)
}

fn link_run(host: &dyn Host, task_id: &str, run_id: &str) -> Result<(), HostError> {
    let mut props = BTreeMap::new();
    props.insert(TASK_RUN_KEY.into(), json!(run_id));
    host.update_properties(task_id, props)
}

fn post_to_conversation(
    host: &dyn Host,
    conversation_id: &str,
    text: &str,
) -> Result<(), HostError> {
    if conversation_id.is_empty() {
        return Ok(());
    }
    host.call_mcp(
        "append_note",
        json!({ "object_id": conversation_id, "text": text }),
    )
    .map(|_| ())
    .or_else(|_| {
        let mut props = BTreeMap::new();
        props.insert("description".into(), json!(text));
        host.update_properties(conversation_id, props)
    })
}

impl TaskDispatcher {
    /// Run a scheduled or triggered prompt on the chosen device (#145). Uses the same
    /// one-shot echo runner as delegated tasks (#143 note: not the full agent loop yet).
    pub fn run_scheduled(
        &self,
        host: &dyn Host,
        space_id: &str,
        agent_id: &str,
        prompt: &str,
    ) -> Result<Option<String>, HostError> {
        let agents = host.query(&ObjectQuery::of_type("system/agent"))?;
        let Some(agent) = agents.into_iter().find(|a| a.id == agent_id) else {
            return Ok(None);
        };
        let grantee = format!("ai:{agent_id}");
        if !host.contributed_grantee_enabled(&grantee)? {
            return Ok(None);
        }
        let task = QueuedTask {
            id: format!("schedule-{agent_id}"),
            space_id: space_id.to_string(),
            agent_id: agent_id.to_string(),
            title: agent.title.clone(),
            body: prompt.to_string(),
            conversation_id: String::new(),
            priority: 0,
        };
        let (_, run_id) = run_agent_prompt(host, &task, prompt).map_err(HostError::Backend)?;
        let _ = agent;
        Ok(run_id)
    }
}

fn run_agent_prompt(
    host: &dyn Host,
    task: &QueuedTask,
    prompt: &str,
) -> Result<(String, Option<String>), String> {
    let agents = host
        .query(&ObjectQuery::of_type("system/agent"))
        .map_err(|e| e.to_string())?;
    let Some(agent) = agents.into_iter().find(|a| a.id == task.agent_id) else {
        return Err("Agent not found.".into());
    };
    let template = agent
        .properties
        .get("oneshot_template")
        .and_then(|v| v.as_str())
        .unwrap_or("echo {prompt}");
    let cli = OneShotCli::from_template(template).map_err(|e| e.to_string())?;
    let ctx = RunContext {
        agent_id: task.agent_id.clone(),
        agent_name: agent.title.clone(),
        space_id: task.space_id.clone(),
        provider_id: String::new(),
        provider_grantee: format!("ai:{}", task.agent_id),
        model: "delegate".into(),
        conversation_id: Some(task.conversation_id.clone()),
    };
    let mut recorder = RunRecorder::new(ctx);
    let stream = cli
        .start(ProviderRequest {
            messages: vec![ChatMessage {
                role: "user".into(),
                content: prompt.to_string(),
            }],
            tools: None,
        })
        .map_err(|e| e.to_string())?;
    let mut summary = String::new();
    for event in stream.collect() {
        if let crate::agent::provider::ProviderEvent::TextDelta(delta) = event {
            summary.push_str(&delta);
        }
    }
    if summary.trim().is_empty() {
        summary = prompt.chars().take(240).collect();
    }
    recorder.add_tokens(summary.len() as u64);
    let run_id = recorder
        .finish(host)
        .map_err(|e| e.to_string())?
        .filter(|id| !id.is_empty());
    Ok((summary, run_id))
}
