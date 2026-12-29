//! Delegated task runs with fake providers: no network, no saved keys, no real vault.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use central_plugin_sdk::{
    Host, HostError, ObjectQuery, ObjectSnapshot, RegisteredMcpTool, Seam, SettingValue,
};
use serde_json::{json, Value};

use super::dispatch::TaskDispatcher;
use super::dispatch_loop::{DispatchLoop, HostSource};
use super::runner::{default_connect, ConnectProvider, STOPPED_MESSAGE};
use crate::agent::openai_compat::OpenAiCompatAdapter;
use crate::agent::provider::{
    AgentProvider, ProviderCapabilities, ProviderConnection, ProviderError, ProviderEvent,
    ProviderRequest, ProviderStream, ProviderUsage, ProviderWire,
};
use crate::agent::rules::RULE_TYPE;
use crate::agent::run::{AgentSafety, AGENT_RUN_TYPE};
use crate::agent::schedule::{ScheduleEngine, DEVICE_TYPE, SCHEDULE_TYPE};
use crate::assistant::AI_ENABLED;

const FAKE_KEY: &str = "fake-key-for-tests";

#[derive(Default)]
struct Inner {
    objects: Vec<ObjectSnapshot>,
    secrets: BTreeMap<String, String>,
    switched_off: BTreeSet<String>,
    ai_off: bool,
    locked: bool,
    next: usize,
}

#[derive(Default)]
pub(super) struct FakeHost(Mutex<Inner>);

impl FakeHost {
    /// A vault with a saved key for OpenAI.
    pub(super) fn new() -> Arc<Self> {
        let host = Self::default();
        host.0
            .lock()
            .unwrap()
            .secrets
            .insert("provider.openai.api_key".into(), FAKE_KEY.into());
        Arc::new(host)
    }

    pub(super) fn add(&self, type_key: &str, title: &str, props: Value) -> String {
        let mut inner = self.0.lock().unwrap();
        inner.next += 1;
        let id = format!("{}-{}", title.to_lowercase(), inner.next);
        let mut snap = ObjectSnapshot::new(&id, "home", type_key, title);
        if let Value::Object(map) = props {
            snap.properties = map.into_iter().collect();
        }
        inner.objects.push(snap);
        id
    }

    pub(super) fn agent(&self, name: &str) -> String {
        self.add(
            "system/agent",
            name,
            json!({ "scoped_spaces": ["home"], "provider": "openai" }),
        )
    }

    pub(super) fn task(&self, title: &str, agent_id: &str) -> String {
        self.add(
            "task",
            title,
            json!({ "status": "To do", "task_agent": agent_id, "task_conversation": "chat-1" }),
        )
    }

    pub(super) fn set(&self, id: &str, key: &str, value: Value) {
        self.update_properties(id, [(key.to_string(), value)].into())
            .unwrap();
    }

    pub(super) fn prop(&self, id: &str, key: &str) -> Value {
        let inner = self.0.lock().unwrap();
        let object = inner.objects.iter().find(|o| o.id == id).unwrap();
        object.properties.get(key).cloned().unwrap_or(Value::Null)
    }

    pub(super) fn of_type(&self, type_key: &str) -> Vec<ObjectSnapshot> {
        let inner = self.0.lock().unwrap();
        inner
            .objects
            .iter()
            .filter(|o| o.type_key == type_key)
            .cloned()
            .collect()
    }

    pub(super) fn chat(&self) -> Vec<String> {
        self.of_type("conversation_message")
            .iter()
            .map(|m| m.properties["body"].as_str().unwrap().to_string())
            .collect()
    }

    fn everything_stored(&self) -> String {
        format!("{:?}", self.0.lock().unwrap().objects)
    }
}

impl Host for FakeHost {
    fn query(&self, q: &ObjectQuery) -> Result<Vec<ObjectSnapshot>, HostError> {
        let inner = self.0.lock().unwrap();
        if inner.locked {
            return Err(HostError::Unsupported);
        }
        Ok(inner
            .objects
            .iter()
            .filter(|o| q.type_key.as_deref().is_none_or(|t| t == o.type_key))
            .filter(|o| q.space_id.as_deref().is_none_or(|s| s == o.space_id))
            .filter(|o| {
                q.filters
                    .iter()
                    .all(|(k, v)| o.properties.get(k) == Some(v))
            })
            .cloned()
            .collect())
    }

    fn create_object(
        &self,
        space_id: &str,
        type_key: &str,
        props: BTreeMap<String, Value>,
    ) -> Result<String, HostError> {
        assert_eq!(space_id, "home");
        let title = props["title"].as_str().unwrap().to_string();
        Ok(self.add(type_key, &title, json!(props)))
    }

    fn update_properties(
        &self,
        object_id: &str,
        props: BTreeMap<String, Value>,
    ) -> Result<(), HostError> {
        let mut inner = self.0.lock().unwrap();
        let object = inner
            .objects
            .iter_mut()
            .find(|o| o.id == object_id)
            .ok_or_else(|| HostError::NotFound(object_id.into()))?;
        object.properties.extend(props);
        Ok(())
    }

    fn contributed_grantee_enabled(&self, key: &str) -> Result<bool, HostError> {
        Ok(!self.0.lock().unwrap().switched_off.contains(key))
    }

    fn setting(&self, key: &str) -> Option<SettingValue> {
        (key == AI_ENABLED).then(|| SettingValue::Bool(!self.0.lock().unwrap().ai_off))
    }

    fn secret(&self, key: &str) -> Result<Option<String>, HostError> {
        Ok(self.0.lock().unwrap().secrets.get(key).cloned())
    }

    fn set_secret(&self, _key: &str, _value: &str) -> Result<(), HostError> {
        Err(HostError::Unsupported)
    }

    fn refresh(&self, _seam: Seam) {}

    fn open_panel(&self, _panel_id: &str) {}

    fn mcp_catalog(&self) -> Result<Vec<RegisteredMcpTool>, HostError> {
        Err(HostError::Unsupported)
    }

    fn call_mcp(&self, _qualified: &str, _args: Value) -> Result<Value, HostError> {
        Err(HostError::Unsupported)
    }
}

/// Answers every request with the same events. With a gate it holds each call until the gate
/// opens or the run is cancelled.
pub(super) struct FakeProvider {
    events: Vec<ProviderEvent>,
    gated: bool,
    open: Mutex<bool>,
    cancelled: Mutex<bool>,
    changed: Condvar,
    calls: AtomicUsize,
    busy: AtomicUsize,
    most_busy: AtomicUsize,
    pub(super) requests: Mutex<Vec<ProviderRequest>>,
    connections: Mutex<Vec<ProviderConnection>>,
}

impl FakeProvider {
    fn with(events: Vec<ProviderEvent>, gated: bool) -> Arc<Self> {
        Arc::new(Self {
            events,
            gated,
            open: Mutex::new(false),
            cancelled: Mutex::new(false),
            changed: Condvar::new(),
            calls: AtomicUsize::new(0),
            busy: AtomicUsize::new(0),
            most_busy: AtomicUsize::new(0),
            requests: Mutex::default(),
            connections: Mutex::default(),
        })
    }

    pub(super) fn replying(text: &str) -> Arc<Self> {
        Self::with(reply(text), false)
    }

    fn gated(text: &str) -> Arc<Self> {
        Self::with(reply(text), true)
    }

    pub(super) fn connect(self: &Arc<Self>) -> ConnectProvider {
        let provider = self.clone();
        Arc::new(move |connection| {
            provider
                .connections
                .lock()
                .unwrap()
                .push(connection.clone());
            Ok(provider.clone())
        })
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    fn open_gate(&self) {
        *self.open.lock().unwrap() = true;
        self.changed.notify_all();
    }
}

impl AgentProvider for FakeProvider {
    fn wire(&self) -> ProviderWire {
        ProviderWire::OpenAiCompat
    }

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities::default()
    }

    fn start(&self, request: ProviderRequest) -> Result<ProviderStream, ProviderError> {
        self.requests.lock().unwrap().push(request);
        let busy = self.busy.fetch_add(1, Ordering::SeqCst) + 1;
        self.most_busy.fetch_max(busy, Ordering::SeqCst);
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.gated {
            let deadline = Instant::now() + Duration::from_secs(10);
            let mut open = self.open.lock().unwrap();
            while !*open && !*self.cancelled.lock().unwrap() && Instant::now() < deadline {
                open = self
                    .changed
                    .wait_timeout(open, Duration::from_millis(5))
                    .unwrap()
                    .0;
            }
        }
        self.busy.fetch_sub(1, Ordering::SeqCst);
        Ok(ProviderStream::from_events(self.events.clone()))
    }

    fn cancel(&self) {
        *self.cancelled.lock().unwrap() = true;
        self.changed.notify_all();
    }
}

fn usage(input: Option<u64>, output: Option<u64>) -> ProviderEvent {
    ProviderEvent::Done {
        usage: ProviderUsage {
            input_tokens: input,
            output_tokens: output,
        },
    }
}

fn reply(text: &str) -> Vec<ProviderEvent> {
    vec![
        ProviderEvent::TextDelta(text.into()),
        // Running totals, as some providers send them: only the last counts.
        usage(Some(30), Some(1)),
        usage(None, Some(12)),
    ]
}

fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !done() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        thread::sleep(Duration::from_millis(5));
    }
}

fn start_loop(host: &Arc<FakeHost>, provider: &Arc<FakeProvider>, every: Duration) -> DispatchLoop {
    let source = host.clone();
    let hosts: HostSource = Arc::new(move |f| {
        f(source.as_ref());
        true
    });
    let tasks = DispatchLoop::new(
        TaskDispatcher::with_connect(provider.connect()),
        hosts,
        every,
    );
    tasks.start();
    tasks
}

#[test]
fn delegated_task_runs_on_the_agents_provider_and_reports_back() {
    let host = FakeHost::new();
    let agent = host.agent("Helper");
    host.set(&agent, "cloud_model_id", json!("model-x"));
    host.set(&agent, "system_prompt", json!("Be brief."));
    host.add(RULE_TYPE, "Answer in English", json!({}));
    let task = host.task("Summarise", &agent);
    host.set(&task, "description", json!("List the open tasks."));
    let provider = FakeProvider::replying(&format!("Three tasks. {FAKE_KEY}"));

    TaskDispatcher::with_connect(provider.connect())
        .scan_now(host.as_ref())
        .unwrap();

    let connections = provider.connections.lock().unwrap();
    assert_eq!(connections[0].entry.id, "openai");
    assert_eq!(connections[0].model, "model-x");
    assert!(connections[0].api_key.as_deref() == Some(FAKE_KEY));
    let requests = provider.requests.lock().unwrap();
    assert!(requests[0].tools.is_none(), "background runs get no tools");
    assert!(requests[0].messages[0].content.starts_with("Be brief."));
    assert!(requests[0].messages[0]
        .content
        .contains("Answer in English"));
    assert_eq!(
        requests[0].messages[1].content,
        "Summarise\n\nList the open tasks."
    );

    assert_eq!(host.prop(&task, "status"), "Done");
    let runs = host.of_type(AGENT_RUN_TYPE);
    assert_eq!(runs.len(), 1);
    assert_eq!(host.prop(&task, "task_agent_run"), json!(runs[0].id));
    assert_eq!(runs[0].properties["tokens_used"], 42);
    assert_eq!(runs[0].properties["run_provider"], "openai");
    assert_eq!(runs[0].properties["run_model"], "model-x");
    assert_eq!(runs[0].properties["run_status"], "Done");
    assert_eq!(host.chat(), ["Three tasks. [removed]\n\nTask: Summarise"]);
    let message = &host.of_type("conversation_message")[0];
    assert_eq!(message.properties["conversation_id"], "chat-1");
    assert_eq!(message.properties["author"], "Helper");
    assert_eq!(message.properties["posted_at"], 1.0);
    assert!(!host.everything_stored().contains(FAKE_KEY));
}

#[test]
fn tasks_that_cannot_run_say_why_once_and_reach_no_provider() {
    let provider = FakeProvider::replying("never");
    let cases: [(&str, fn(&FakeHost, &str)); 6] = [
        ("Helper has no provider set up yet.", |h, a| {
            h.set(a, "provider", Value::Null)
        }),
        ("Helper has no provider set up yet.", |h, a| {
            h.set(a, "provider", json!("custom"))
        }),
        ("Helper has no API key saved for OpenAI yet.", |h, _| {
            h.0.lock().unwrap().secrets.clear()
        }),
        ("This agent's provider can't see this task.", |h, a| {
            h.0.lock().unwrap().switched_off.insert(format!("ai:{a}"));
        }),
        ("Helper isn't allowed in this task's Space.", |h, a| {
            h.set(a, "scoped_spaces", json!(["work"]))
        }),
        ("The agent for this task no longer exists.", |h, a| {
            h.0.lock().unwrap().objects.retain(|o| o.id != a)
        }),
    ];
    for (message, arrange) in cases {
        let host = FakeHost::new();
        let agent = host.agent("Helper");
        let task = host.task("Summarise", &agent);
        arrange(host.as_ref(), &agent);
        let dispatcher = TaskDispatcher::with_connect(provider.connect());
        for _ in 0..3 {
            dispatcher.scan_now(host.as_ref()).unwrap();
        }
        assert_eq!(host.chat(), [message]);
        assert_eq!(host.prop(&task, "status"), "To do");
        assert!(host.of_type(AGENT_RUN_TYPE).is_empty());
    }
    assert_eq!(provider.calls(), 0);
}

#[test]
fn failed_task_is_parked_until_it_leaves_to_do() {
    let host = FakeHost::new();
    let agent = host.agent("Helper");
    let task = host.task("Summarise", &agent);
    let provider = FakeProvider::with(
        vec![
            usage(Some(5), None),
            ProviderEvent::Error(format!("refused {FAKE_KEY}")),
        ],
        false,
    );
    let dispatcher = TaskDispatcher::with_connect(provider.connect());
    dispatcher.scan_now(host.as_ref()).unwrap();
    dispatcher.scan_now(host.as_ref()).unwrap();
    assert_eq!(provider.calls(), 1);
    assert_eq!(host.chat(), ["Helper couldn't finish: refused [removed]."]);
    assert_eq!(host.prop(&task, "status"), "To do");
    let runs = host.of_type(AGENT_RUN_TYPE);
    assert_eq!(runs[0].properties["run_status"], "Failed");
    assert_eq!(runs[0].properties["tokens_used"], 5);
    assert!(!host.everything_stored().contains(FAKE_KEY));

    // The owner moves it away and back: that is a new try.
    host.set(&task, "status", json!("Backlog"));
    dispatcher.scan_now(host.as_ref()).unwrap();
    host.set(&task, "status", json!("To do"));
    dispatcher.scan_now(host.as_ref()).unwrap();
    assert_eq!(provider.calls(), 2);
}

#[test]
fn empty_replies_and_command_errors_never_echo_the_prompt_or_error_output() {
    for (events, message) in [
        (
            vec![usage(None, None)],
            "Helper couldn't finish: the reply was empty.",
        ),
        (
            vec![ProviderEvent::Error(
                "tool exited with an error: bad key abc".into(),
            )],
            "Helper couldn't finish: tool exited with an error.",
        ),
    ] {
        let host = FakeHost::new();
        let agent = host.agent("Helper");
        host.task("Summarise", &agent);
        let provider = FakeProvider::with(events, false);
        TaskDispatcher::with_connect(provider.connect())
            .scan_now(host.as_ref())
            .unwrap();
        assert_eq!(host.chat(), [message]);
    }
}

#[test]
fn command_template_comes_before_the_provider() {
    let host = FakeHost::new();
    let agent = host.agent("Helper");
    let template = if cfg!(windows) {
        "cmd /C echo from-template"
    } else {
        "echo from-template"
    };
    host.set(&agent, "oneshot_template", json!(template));
    host.task("Summarise", &agent);
    let provider = FakeProvider::replying("from provider");
    TaskDispatcher::with_connect(provider.connect())
        .scan_now(host.as_ref())
        .unwrap();
    assert_eq!(host.chat(), ["from-template\n\nTask: Summarise"]);
    assert_eq!(provider.calls(), 0);
}

#[test]
fn providers_without_a_request_path_fail_clearly() {
    let host = FakeHost::new();
    let agent = host.agent("Helper");
    host.set(&agent, "provider", json!("anthropic"));
    host.0
        .lock()
        .unwrap()
        .secrets
        .insert("provider.anthropic.api_key".into(), FAKE_KEY.into());
    host.task("Summarise", &agent);
    TaskDispatcher::with_connect(default_connect())
        .scan_now(host.as_ref())
        .unwrap();
    assert_eq!(
        host.chat(),
        ["Helper couldn't finish: Central can't send requests to Anthropic yet."]
    );
}

#[test]
fn racing_scans_run_each_task_once_and_one_per_agent() {
    let host = FakeHost::new();
    let (a, b) = (host.agent("Ann"), host.agent("Bo"));
    let tasks: Vec<String> = (0..6)
        .map(|i| host.task(&format!("T{i}"), if i % 2 == 0 { &a } else { &b }))
        .collect();
    let provider = FakeProvider::gated("ok");
    let dispatcher = TaskDispatcher::with_connect(provider.connect());
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| dispatcher.scan_now(host.as_ref()).unwrap());
        }
        // Different agents run side by side.
        wait_until("both agents", || provider.busy.load(Ordering::SeqCst) == 2);
        provider.open_gate();
    });
    dispatcher.scan_now(host.as_ref()).unwrap();
    assert_eq!(provider.calls(), 6);
    assert_eq!(provider.most_busy.load(Ordering::SeqCst), 2);
    assert!(tasks.iter().all(|t| host.prop(t, "status") == "Done"));
}

#[test]
fn loop_scans_at_start_then_on_the_interval_without_double_runs() {
    let host = FakeHost::new();
    host.0.lock().unwrap().locked = true;
    let (a, b) = (host.agent("Ann"), host.agent("Bo"));
    let first = host.task("First", &a);
    let provider = FakeProvider::gated("ok");
    let tasks = start_loop(&host, &provider, Duration::from_millis(20));
    thread::sleep(Duration::from_millis(60));
    assert_eq!(provider.calls(), 0);
    // The vault opens after the plugin started.
    host.0.lock().unwrap().locked = false;
    wait_until("the first run", || provider.calls() == 1);
    // Later ticks skip the busy agent but still reach another one.
    host.task("Second", &b);
    wait_until("the other agent", || provider.calls() == 2);
    thread::sleep(Duration::from_millis(100));
    assert_eq!(provider.calls(), 2);
    provider.open_gate();
    wait_until("the result", || host.prop(&first, "status") == "Done");
    tasks.stop(Some(host.as_ref()));
}

#[test]
fn loop_does_nothing_while_ai_is_off_and_scans_at_once_when_started_again() {
    let host = FakeHost::new();
    host.0.lock().unwrap().ai_off = true;
    let agent = host.agent("Helper");
    host.task("Summarise", &agent);
    let provider = FakeProvider::replying("ok");
    let tasks = start_loop(&host, &provider, Duration::from_secs(3600));
    thread::sleep(Duration::from_millis(60));
    assert_eq!(provider.calls(), 0);
    host.0.lock().unwrap().ai_off = false;
    tasks.start();
    wait_until("the run", || provider.calls() == 1);
    tasks.stop(None);
}

#[test]
fn stopping_the_plugin_cancels_the_run_and_puts_the_task_back() {
    for with_host in [true, false] {
        let host = FakeHost::new();
        let agent = host.agent("Helper");
        let task = host.task("Summarise", &agent);
        let provider = FakeProvider::gated("too late");
        let tasks = start_loop(&host, &provider, Duration::from_millis(20));
        wait_until("the run", || provider.calls() == 1);
        assert_eq!(host.prop(&task, "status"), "In progress");
        tasks.stop(with_host.then_some(host.as_ref() as &dyn Host));
        if with_host {
            assert_eq!(host.prop(&task, "status"), "To do", "put back at once");
        }
        assert!(*provider.cancelled.lock().unwrap());
        wait_until("the task", || host.prop(&task, "status") == "To do");
        thread::sleep(Duration::from_millis(100));
        assert_eq!(provider.calls(), 1, "no scan after stop");
        assert_eq!(host.prop(&task, "status"), "To do");
        assert!(host.chat().is_empty());
        assert!(host.of_type(AGENT_RUN_TYPE).is_empty());

        // Turned on again: the task was never finished, so it runs.
        provider.open_gate();
        tasks.start();
        wait_until("the second run", || host.prop(&task, "status") == "Done");
        assert_eq!(provider.calls(), 2);
        tasks.stop(None);
    }
}

#[test]
fn stop_all_reaches_a_background_run() {
    let host = FakeHost::new();
    let agent = host.agent("Stoppable");
    let task = host.task("Summarise", &agent);
    let provider = FakeProvider::gated("too late");
    let safety = AgentSafety::new();
    let dispatcher = TaskDispatcher::with_connect(provider.connect()).with_safety(safety.clone());
    thread::scope(|s| {
        s.spawn(|| dispatcher.scan_now(host.as_ref()).unwrap());
        wait_until("the run", || provider.calls() == 1);
        assert_eq!(safety.stop_all().cancelled, 1);
    });
    dispatcher.scan_now(host.as_ref()).unwrap();
    assert_eq!(provider.calls(), 1, "a stopped task isn't started again");
    assert_eq!(host.prop(&task, "status"), "To do");
    assert_eq!(host.chat(), [STOPPED_MESSAGE]);
    assert_eq!(
        host.of_type(AGENT_RUN_TYPE)[0].properties["run_status"],
        "Stopped"
    );
}

#[test]
fn schedule_that_fails_or_has_no_repeat_is_not_run_every_tick() {
    let host = FakeHost::new();
    host.add(DEVICE_TYPE, "This", json!({}));
    let device = host.of_type(DEVICE_TYPE)[0].id.clone();
    let agent = host.agent("Helper");
    host.set(&agent, "provider", Value::Null);
    let past = "2020-01-01T08:00:00+00:00";
    let schedule = |title: &str, repeat: &str| {
        host.add(
            SCHEDULE_TYPE,
            title,
            json!({
                "schedule_agent": agent,
                "schedule_prompt": "Plan my day",
                "schedule_repeat": repeat,
                "schedule_run_on_device": device,
                "schedule_next_run": past,
            }),
        )
    };
    let (daily, once) = (schedule("Daily", "daily 08:00"), schedule("Once", ""));
    let now = chrono::Local::now();
    ScheduleEngine::new().tick(host.as_ref(), now).unwrap();
    let next = host.prop(&daily, "schedule_next_run");
    assert!(crate::agent::schedule::parse_next_run(next.as_str().unwrap()).unwrap() > now);
    assert_eq!(host.prop(&once, "schedule_next_run"), "");
}

#[test]
fn openai_stream_usage_is_read() {
    let events = OpenAiCompatAdapter::parse_fixture_sse(
        "data: {\"choices\":[{\"delta\":{\"content\":\"Hi\"}}],\"usage\":null}\n\
         data: {\"choices\":[],\"usage\":{\"prompt_tokens\":7,\"completion_tokens\":2}}\n\
         data: [DONE]\n",
    )
    .unwrap();
    assert!(events.iter().any(|e| matches!(
        e,
        ProviderEvent::Done { usage } if usage.input_tokens == Some(7) && usage.output_tokens == Some(2)
    )));
}
