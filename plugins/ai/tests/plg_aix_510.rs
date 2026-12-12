//! Dewey: `PLG.AIX.510.502.COR` — Agent Hub delegate tool and task dispatcher (#143).

use std::collections::BTreeMap;
use std::sync::Mutex;

use central_plugin_ai::agent::hub::{
    self, delegate, dispatch::first_paragraph, usage::sum_runs, AgentRecord, AgentRunner, ChatSink,
    DelegateCaller, DelegateRefusal, DelegateRequest, DispatchOutcome, Dispatcher, HostChatSink,
    RunOutcome, TaskRecord,
};
use central_plugin_sdk::{
    serde_json::{json, Value},
    ContributedGrantee, Host, HostError, ObjectQuery, ObjectSnapshot, RegisteredMcpTool, Seam,
    SettingValue,
};
use chrono::{TimeZone, Utc};

#[derive(Default)]
struct VaultHost {
    objects: Mutex<Vec<ObjectSnapshot>>,
    off: Mutex<Vec<String>>,
    grantees: Mutex<Vec<String>>,
    front_desk: Option<String>,
}

impl VaultHost {
    fn add(&self, id: &str, space: &str, ty: &str, title: &str, props: Value) {
        let mut snap = ObjectSnapshot::new(id, space, ty, title);
        if let Value::Object(map) = props {
            snap.properties = map.into_iter().collect();
        }
        self.objects.lock().unwrap().push(snap);
    }
    fn of_type(&self, ty: &str) -> Vec<ObjectSnapshot> {
        self.objects
            .lock()
            .unwrap()
            .iter()
            .filter(|o| o.type_key == ty)
            .cloned()
            .collect()
    }
    fn get(&self, id: &str) -> ObjectSnapshot {
        self.objects
            .lock()
            .unwrap()
            .iter()
            .find(|o| o.id == id)
            .cloned()
            .unwrap()
    }
    fn status(&self, id: &str) -> String {
        self.get(id).properties["status"]
            .as_str()
            .unwrap()
            .to_string()
    }
}

impl Host for VaultHost {
    fn query(&self, q: &ObjectQuery) -> Result<Vec<ObjectSnapshot>, HostError> {
        Ok(self
            .objects
            .lock()
            .unwrap()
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
        let mut objects = self.objects.lock().unwrap();
        let id = format!("obj-{}", objects.len() + 1);
        let title = props
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let mut snap = ObjectSnapshot::new(&id, space_id, type_key, title);
        snap.properties = props;
        objects.push(snap);
        Ok(id)
    }
    fn update_properties(
        &self,
        object_id: &str,
        props: BTreeMap<String, Value>,
    ) -> Result<(), HostError> {
        let mut objects = self.objects.lock().unwrap();
        let obj = objects
            .iter_mut()
            .find(|o| o.id == object_id)
            .ok_or_else(|| HostError::NotFound(object_id.into()))?;
        obj.properties.extend(props);
        Ok(())
    }
    fn setting(&self, key: &str) -> Option<SettingValue> {
        (key == hub::SETTING_FRONT_DESK)
            .then(|| self.front_desk.clone().map(SettingValue::Text))
            .flatten()
    }
    fn secret(&self, _: &str) -> Result<Option<String>, HostError> {
        Ok(None)
    }
    fn set_secret(&self, _: &str, _: &str) -> Result<(), HostError> {
        Ok(())
    }
    fn refresh(&self, _: Seam) {}
    fn open_panel(&self, _: &str) {}
    fn mcp_catalog(&self) -> Result<Vec<RegisteredMcpTool>, HostError> {
        Ok(vec![])
    }
    fn call_mcp(&self, _: &str, _: Value) -> Result<Value, HostError> {
        Ok(Value::Null)
    }
    fn ensure_contributed_grantee(&self, g: ContributedGrantee) -> Result<(), HostError> {
        let mut list = self.grantees.lock().unwrap();
        if !list.contains(&g.key) {
            list.push(g.key);
        }
        Ok(())
    }
    fn contributed_grantee_enabled(&self, key: &str) -> Result<bool, HostError> {
        Ok(!self.off.lock().unwrap().iter().any(|k| k == key))
    }
}

/// Records every run; fails when the task title says so.
#[derive(Default)]
struct FakeRunner {
    log: Mutex<Vec<String>>,
}

impl AgentRunner for FakeRunner {
    fn run(
        &self,
        agent: &AgentRecord,
        task: &TaskRecord,
        prompt: &str,
    ) -> Result<RunOutcome, String> {
        self.log
            .lock()
            .unwrap()
            .push(format!("{}:{}", agent.id, task.title));
        if prompt.contains("offline") {
            return Err("provider offline".into());
        }
        Ok(RunOutcome {
            reply: format!("Done: {}\n\nMore detail that stays out.", task.title),
            run_id: Some("run-1".into()),
            tokens_in: 10,
            tokens_out: 5,
        })
    }
}

#[derive(Default)]
struct Chat {
    posts: Mutex<Vec<(String, String)>>,
}

impl ChatSink for Chat {
    fn post(&self, conversation_id: &str, _author: &str, text: &str, _task_id: &str) {
        self.posts
            .lock()
            .unwrap()
            .push((conversation_id.to_string(), text.to_string()));
    }
}

fn fixture() -> VaultHost {
    let host = VaultHost::default();
    host.add(
        "front",
        "space-a",
        hub::AGENT_TYPE,
        "Claude",
        json!({ "mcp_tool_grants": { "delegate": "allow" }, "routing_preference": "cloud_only" }),
    );
    host.add(
        "worker",
        "space-a",
        hub::AGENT_TYPE,
        "Research",
        json!({ "mcp_tool_grants": ["delegate"], "routing_preference": "cloud_only" }),
    );
    host.add(
        "local",
        "space-a",
        hub::AGENT_TYPE,
        "Pepper",
        json!({ "routing_preference": "local_only", "scoped_spaces": ["space-b"] }),
    );
    host.add("nogrant", "space-a", hub::AGENT_TYPE, "Clerk", json!({}));
    host.add("other", "space-b", hub::AGENT_TYPE, "Elsewhere", json!({}));
    host.add("run-1", "space-a", hub::AGENT_RUN_TYPE, "Run", json!({}));
    host
}

fn req(target: &str, title: &str) -> DelegateRequest {
    DelegateRequest {
        space_id: "space-a".into(),
        target_agent_id: target.into(),
        title: title.into(),
        body: "Please".into(),
    }
}

/// Dewey: `PLG.AIX.510.502.COR`
#[test]
fn plg_aix_510_502_delegate_and_dispatch() {
    let host = fixture();
    let conv = Some("conv-1".to_string());
    let front = DelegateCaller::front_desk("front", conv.clone());
    let tasks_before = host.of_type(hub::TASK_TYPE).len();

    // Refusals create no Task.
    let refused = [
        (
            DelegateCaller::front_desk("nogrant", None),
            req("worker", "x"),
            DelegateRefusal::NoGrant,
        ),
        (
            front.clone(),
            req("front", "x"),
            DelegateRefusal::SelfTarget,
        ),
        (
            front.clone(),
            req("other", "x"),
            DelegateRefusal::NoSharedSpace,
        ),
        (
            DelegateCaller {
                depth: 2,
                ..front.clone()
            },
            req("worker", "x"),
            DelegateRefusal::TooDeep,
        ),
        (
            DelegateCaller {
                holds_private: true,
                ..front.clone()
            },
            req("worker", "x"),
            DelegateRefusal::PrivateContent,
        ),
        (
            front.clone(),
            req("missing", "x"),
            DelegateRefusal::UnknownTarget,
        ),
    ];
    for (caller, request, want) in refused {
        let got = delegate(&host, &caller, &request).unwrap_err();
        assert_eq!(got, want);
        assert!(!got.message().is_empty());
    }
    assert_eq!(host.of_type(hub::TASK_TYPE).len(), tasks_before);
    assert_eq!(
        DelegateRefusal::PrivateContent.message(),
        "This chat holds private content. Pick an agent with a Local provider."
    );

    // Private content may go to a Local agent.
    let private_ok = DelegateCaller {
        holds_private: true,
        ..front.clone()
    };
    let local_task = delegate(&host, &private_ok, &req("local", "local job")).unwrap();

    // A request becomes an ordinary Task: Status To do, Agent and Conversation set.
    let t1 = delegate(&host, &front, &req("worker", "first")).unwrap();
    let snap = host.get(&t1);
    assert_eq!(snap.type_key, "task");
    assert_eq!(snap.properties["status"], json!("To do"));
    assert_eq!(snap.properties["agent"], json!(["worker"]));
    assert_eq!(snap.properties["conversation"], json!(["conv-1"]));
    assert_eq!(snap.properties["description"], json!("Please"));

    // Queue: Priority first, then created order.
    let t2 = delegate(&host, &front, &req("worker", "second")).unwrap();
    let urgent = delegate(&host, &front, &req("worker", "urgent")).unwrap();
    host.update_properties(&urgent, [("priority".to_string(), json!("High"))].into())
        .unwrap();
    let failing = delegate(&host, &front, &req("worker", "offline job")).unwrap();
    let dispatcher = Dispatcher::new();
    let order: Vec<String> = dispatcher
        .queue(&host)
        .unwrap()
        .into_iter()
        .map(|t| t.id)
        .collect();
    assert_eq!(
        order,
        vec![
            urgent.clone(),
            local_task.clone(),
            t1.clone(),
            t2.clone(),
            failing.clone()
        ]
    );

    // Pepper's provider is switched off: never sent, chat says why.
    let pepper = hub::agent(&host, "local").unwrap().unwrap();
    host.off.lock().unwrap().push(pepper.grantee_key());

    let runner = FakeRunner::default();
    let chat = Chat::default();
    let outcomes = dispatcher.scan(&host, &runner, &chat).unwrap();
    assert!(outcomes.contains(&DispatchOutcome::Withheld {
        task_id: local_task.clone()
    }));
    assert!(outcomes.contains(&DispatchOutcome::Done {
        task_id: t1.clone()
    }));
    assert!(outcomes.contains(&DispatchOutcome::Failed {
        task_id: failing.clone(),
        error: "provider offline".into()
    }));
    // One agent, one run at a time, in queue order; the withheld Task never ran.
    assert_eq!(
        *runner.log.lock().unwrap(),
        vec![
            "worker:urgent",
            "worker:first",
            "worker:second",
            "worker:offline job"
        ]
    );
    assert!(!dispatcher.is_running("worker"));
    assert!(host
        .grantees
        .lock()
        .unwrap()
        .contains(&pepper.grantee_key()));

    assert_eq!(host.status(&t1), "Done");
    assert_eq!(host.status(&urgent), "Done");
    assert_eq!(host.status(&failing), "To do");
    assert_eq!(host.status(&local_task), "To do");
    // The run links to the Task.
    let run = host.get("run-1");
    assert!(run.properties["changed_objects"]
        .as_array()
        .unwrap()
        .contains(&json!(t1)));

    // Result, error and refusal post into the same chat.
    let posts = chat.posts.lock().unwrap().clone();
    assert!(posts.iter().all(|(c, _)| c == "conv-1"));
    assert!(posts
        .iter()
        .any(|(_, t)| t == "Finished “first”: Done: first"));
    assert!(posts
        .iter()
        .any(|(_, t)| t == "Couldn't finish “offline job”: provider offline"));
    assert!(posts
        .iter()
        .any(|(_, t)| t == "This agent's provider can't see this task."));

    // Parked Tasks don't loop; a retry lets one run again.
    let runner2 = FakeRunner::default();
    assert!(dispatcher.scan(&host, &runner2, &chat).unwrap().is_empty());
    host.off.lock().unwrap().clear();
    dispatcher.retry(&local_task);
    let again = dispatcher.scan(&host, &runner2, &chat).unwrap();
    assert_eq!(
        again,
        vec![DispatchOutcome::Done {
            task_id: local_task.clone()
        }]
    );

    // Depth: a Task delegated from a delegated run runs one level deeper.
    dispatcher.record_depth(&t1, 1);
    assert_eq!(dispatcher.depth_of(&t1), 2);
    assert_eq!(dispatcher.depth_of("unknown"), 1);

    // Host chat sink writes conversation_message objects in the Task's Space.
    HostChatSink { host: &host }.post("conv-1", "Research", "hello", &t1);
    let msg = host
        .of_type(hub::MESSAGE_TYPE)
        .into_iter()
        .find(|m| m.properties.get("body") == Some(&json!("hello")))
        .unwrap();
    assert_eq!(msg.space_id, "space-a");
    assert_eq!(msg.properties["task_id"], json!(t1));
    assert_eq!(first_paragraph("\n\nOne.\n\nTwo."), "One.");

    // Front desk: saved choice, else the first Agent.
    assert_eq!(hub::front_desk(&host).unwrap().unwrap().id, "front");
    let saved = VaultHost {
        front_desk: Some("worker".into()),
        ..fixture()
    };
    assert_eq!(hub::front_desk(&saved).unwrap().unwrap().id, "worker");
    let gone = VaultHost {
        front_desk: Some("deleted".into()),
        ..fixture()
    };
    assert_eq!(hub::front_desk(&gone).unwrap().unwrap().id, "front");

    // Usage per provider sums Agent runs for today and the last 7 days.
    let now = Utc.with_ymd_and_hms(2026, 12, 12, 12, 0, 0).unwrap();
    let mk = |id: &str, provider: &str, at: &str, props: Value| {
        let mut s = ObjectSnapshot::new(id, "space-a", hub::AGENT_RUN_TYPE, "Run");
        let mut map: BTreeMap<String, Value> = match props {
            Value::Object(m) => m.into_iter().collect(),
            _ => BTreeMap::new(),
        };
        map.insert("provider".into(), json!(provider));
        map.insert("started_at".into(), json!(at));
        s.properties = map;
        s
    };
    let runs = vec![
        mk(
            "a",
            "Anthropic",
            "2026-12-12T09:00:00Z",
            json!({ "tokens_in": 100, "tokens_out": 20 }),
        ),
        mk(
            "b",
            "Anthropic",
            "2026-12-09T09:00:00Z",
            json!({ "tokens_in": 1, "tokens_out": 2 }),
        ),
        mk(
            "c",
            "Ollama",
            "2026-12-12T01:00:00Z",
            json!({ "tokens_used": 7 }),
        ),
        mk(
            "d",
            "Ollama",
            "2026-11-01T01:00:00Z",
            json!({ "tokens_used": 999 }),
        ),
    ];
    let rows = sum_runs(&runs, now);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].provider, "Anthropic");
    assert_eq!(
        (
            rows[0].today_in,
            rows[0].today_out,
            rows[0].week_in,
            rows[0].week_out
        ),
        (100, 20, 101, 22)
    );
    assert_eq!((rows[1].today_total(), rows[1].week_total()), (7, 7));
}
