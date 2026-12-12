//! Dewey: `PLG.AIX.510.401.COR`, `PLG.AIX.510.501.COR` — agent policy gate, runs, Undo,
//! approvals, Stop all and Rules (CNTRL-F-015 / #141).

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use central_plugin_ai::agent::policy::{
    allowed_grants, decide, validate_override, AgentScope, EffectClass, PolicyDecision, ToolGrant,
};
use central_plugin_ai::agent::rules::{
    build_system_prompt, collect_rules, RULES_HEADING, RULE_TYPE,
};
use central_plugin_ai::agent::run::{
    find_run, gate_call, redact_arguments, run_approvals, run_tool_calls, undo_run, AgentSafety,
    ApprovalAnswer, GateOutcome, RunContext, RunRecorder, RunStatus, UndoOutcome, AGENT_RUN_TYPE,
    PROVIDER_OFF_MESSAGE,
};
use central_plugin_sdk::{
    serde_json::{json, Value},
    Host, HostError, ObjectQuery, ObjectSnapshot, RegisteredMcpTool, Seam, SettingValue,
};

#[derive(Default)]
struct MemHost {
    objects: Mutex<Vec<ObjectSnapshot>>,
    binned: Mutex<Vec<String>>,
    grantee_on: AtomicBool,
    next: AtomicUsize,
}

impl MemHost {
    fn new() -> Self {
        let h = Self::default();
        h.grantee_on.store(true, Ordering::SeqCst);
        h
    }

    fn add(&self, space: &str, type_key: &str, title: &str, props: Value) -> String {
        let id = format!("o{}", self.next.fetch_add(1, Ordering::SeqCst));
        let mut snap = ObjectSnapshot::new(&id, space, type_key, title);
        if let Value::Object(map) = props {
            snap.properties = map.into_iter().collect();
        }
        self.objects.lock().unwrap().push(snap);
        id
    }

    fn prop(&self, id: &str, key: &str) -> Option<Value> {
        self.objects
            .lock()
            .unwrap()
            .iter()
            .find(|o| o.id == id)
            .and_then(|o| o.properties.get(key).cloned())
    }
}

impl Host for MemHost {
    fn query(&self, q: &ObjectQuery) -> Result<Vec<ObjectSnapshot>, HostError> {
        Ok(self
            .objects
            .lock()
            .unwrap()
            .iter()
            .filter(|o| q.type_key.as_deref().is_none_or(|t| t == o.type_key))
            .filter(|o| q.space_id.as_deref().is_none_or(|s| s == o.space_id))
            .filter(|o| !self.binned.lock().unwrap().contains(&o.id))
            .cloned()
            .collect())
    }

    fn create_object(
        &self,
        space_id: &str,
        type_key: &str,
        mut props: BTreeMap<String, Value>,
    ) -> Result<String, HostError> {
        let title = props
            .remove("title")
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_default();
        Ok(self.add(
            space_id,
            type_key,
            &title,
            Value::Object(props.into_iter().collect()),
        ))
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

    fn move_to_bin(&self, object_id: &str) -> Result<(), HostError> {
        self.binned.lock().unwrap().push(object_id.to_string());
        Ok(())
    }

    fn contributed_grantee_enabled(&self, _key: &str) -> Result<bool, HostError> {
        Ok(self.grantee_on.load(Ordering::SeqCst))
    }

    fn setting(&self, _key: &str) -> Option<SettingValue> {
        None
    }
    fn secret(&self, _key: &str) -> Result<Option<String>, HostError> {
        Ok(None)
    }
    fn set_secret(&self, _key: &str, _value: &str) -> Result<(), HostError> {
        Ok(())
    }
    fn refresh(&self, _seam: Seam) {}
    fn open_panel(&self, _panel_id: &str) {}
    fn mcp_catalog(&self) -> Result<Vec<RegisteredMcpTool>, HostError> {
        Ok(Vec::new())
    }
    fn call_mcp(&self, _qualified: &str, _args: Value) -> Result<Value, HostError> {
        Err(HostError::Unsupported)
    }

    fn query_for_plugin(
        &self,
        _plugin_id: &str,
        q: &ObjectQuery,
    ) -> Result<Vec<ObjectSnapshot>, HostError> {
        self.query(q)
    }
}

fn ctx() -> RunContext {
    RunContext {
        agent_id: "agent-1".into(),
        agent_name: "Planner".into(),
        space_id: "home".into(),
        provider_id: "prov-1".into(),
        provider_grantee: "provider:openai".into(),
        model: "test-model".into(),
        conversation_id: Some("conv-1".into()),
    }
}

/// Dewey: `PLG.AIX.510.401.COR`
#[test]
fn plg_aix_510_401_policy_gate_runs_undo_approvals_and_stop_all() {
    // --- Policy gate: defaults by effect class, scope and overrides that only tighten.
    let mut scope = AgentScope::new(["home"]);
    assert_eq!(
        decide(&scope, "read_notes", Some(EffectClass::Read), Some("home")),
        PolicyDecision::Allow
    );
    assert_eq!(
        decide(&scope, "edit_note", Some(EffectClass::Write), Some("home")),
        PolicyDecision::Allow
    );
    assert_eq!(
        decide(&scope, "send_mail", Some(EffectClass::Outside), None),
        PolicyDecision::Ask
    );
    assert_eq!(decide(&scope, "untyped", None, None), PolicyDecision::Ask);
    assert_eq!(
        decide(&scope, "rm_remote", Some(EffectClass::OutsideDelete), None),
        PolicyDecision::Never
    );
    assert_eq!(
        decide(&scope, "pay", Some(EffectClass::Money), None),
        PolicyDecision::Never
    );
    assert_eq!(
        decide(&scope, "read_notes", Some(EffectClass::Read), Some("work")),
        PolicyDecision::Never,
        "a Space outside the agent's scope is refused"
    );
    assert!(scope
        .set_grant("send_mail", Some(EffectClass::Outside), ToolGrant::Allow)
        .is_err());
    assert!(validate_override("pay", Some(EffectClass::Money), ToolGrant::Ask).is_err());
    assert_eq!(allowed_grants(EffectClass::Money), &[ToolGrant::Never]);
    scope
        .set_grant("edit_note", Some(EffectClass::Write), ToolGrant::Ask)
        .unwrap();
    assert_eq!(
        decide(&scope, "edit_note", Some(EffectClass::Write), Some("home")),
        PolicyDecision::Ask
    );
    // A stored loosening override (older build) is ignored.
    let loose = AgentScope::new(["home"]).with_grants_value(&json!({ "send_mail": "allow" }));
    assert_eq!(
        decide(&loose, "send_mail", Some(EffectClass::Outside), None),
        PolicyDecision::Ask
    );
    assert_eq!(
        scope.grants_value(),
        json!({ "edit_note": "ask" }),
        "Tool grants round-trip"
    );

    // --- Credentials never reach a run.
    let red =
        redact_arguments(&json!({ "to": "a@b.c", "api_key": "sk-1", "nested": { "Token": "t" } }));
    assert_eq!(red["api_key"], "[removed]");
    assert_eq!(red["nested"]["Token"], "[removed]");
    assert_eq!(red["to"], "a@b.c");

    // --- A read-only turn makes no run.
    let host = MemHost::new();
    let safety = AgentSafety::new();
    let open = AgentScope::new(["home"]);
    let mut reads = RunRecorder::new(ctx());
    assert!(matches!(
        gate_call(
            &safety,
            &open,
            &mut reads,
            "s0",
            "read_notes",
            Some(EffectClass::Read),
            Some("home"),
            None,
            &json!({}),
            None
        ),
        GateOutcome::Run { .. }
    ));
    assert_eq!(reads.finish(&host).unwrap(), None);

    // --- A writing turn makes a run; Undo reverts in reverse order and bins created objects.
    let note = host.add("home", "note", "Groceries", json!({ "status": "open" }));
    let mut rec = RunRecorder::new(ctx());
    let GateOutcome::Run { call } = gate_call(
        &safety,
        &open,
        &mut rec,
        "s1",
        "edit_note",
        Some(EffectClass::Write),
        Some("home"),
        Some(&note),
        &json!({ "status": "done", "api_key": "sk-1" }),
        None,
    ) else {
        panic!("write should run");
    };
    rec.record_updated(call, &note, "status", json!("open"));
    host.update_properties(&note, [("status".to_string(), json!("done"))].into())
        .unwrap();
    let GateOutcome::Run { call: c2 } = gate_call(
        &safety,
        &open,
        &mut rec,
        "s1",
        "create_note",
        Some(EffectClass::Write),
        Some("home"),
        None,
        &json!({ "title": "New" }),
        None,
    ) else {
        panic!("create should run");
    };
    let created = host.add("home", "note", "New", json!({}));
    rec.record_created(c2, &created);
    rec.add_tokens(42);
    let run_id = rec
        .finish(&host)
        .unwrap()
        .expect("writing turn makes a run");
    let run = find_run(&host, &run_id).unwrap();
    assert_eq!(run.type_key, AGENT_RUN_TYPE);
    assert_eq!(run.title, "Planner run");
    assert_eq!(run.properties["run_status"], "Done");
    assert_eq!(run.properties["tokens_used"], 42);
    assert_eq!(run.properties["changed_objects"], json!([note, created]));
    let calls = run_tool_calls(&run);
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].arguments["api_key"], "[removed]");

    // Provider switched off: Undo changes nothing.
    host.grantee_on.store(false, Ordering::SeqCst);
    let off = undo_run(&host, &run_id).unwrap();
    assert_eq!(off, UndoOutcome::ProviderOff);
    assert_eq!(off.message(), PROVIDER_OFF_MESSAGE);
    assert_eq!(host.prop(&note, "status"), Some(json!("done")));
    assert!(host.binned.lock().unwrap().is_empty());

    host.grantee_on.store(true, Ordering::SeqCst);
    assert_eq!(
        undo_run(&host, &run_id).unwrap(),
        UndoOutcome::Undone {
            restored: 1,
            binned: 1,
            outside: 0
        }
    );
    assert_eq!(host.prop(&note, "status"), Some(json!("open")));
    assert_eq!(*host.binned.lock().unwrap(), vec![created.clone()]);
    assert_eq!(
        host.prop(&run_id, "run_status"),
        Some(json!(RunStatus::Undone.as_str()))
    );
    assert_eq!(
        undo_run(&host, &run_id).unwrap(),
        UndoOutcome::AlreadyUndone
    );

    // --- Ask: the call waits on an approval card; Allow once runs it, Decline refuses it.
    let safety2 = safety.clone();
    let answerer = std::thread::spawn(move || {
        for answer in [ApprovalAnswer::AllowOnce, ApprovalAnswer::Declined] {
            loop {
                if let Some(p) = safety2.approvals.pending().first().cloned() {
                    assert_eq!(p.agent_name, "Planner");
                    assert!(!p.summary.contains("sk-1"));
                    assert!(safety2.approvals.answer(p.id, answer));
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    });
    let mut asked = RunRecorder::new(ctx());
    let wait = Some(Duration::from_secs(5));
    assert!(matches!(
        gate_call(
            &safety,
            &open,
            &mut asked,
            "s2",
            "send_mail",
            Some(EffectClass::Outside),
            None,
            Some("mail"),
            &json!({ "to": "x@y.z", "token": "sk-1" }),
            wait
        ),
        GateOutcome::Run { .. }
    ));
    assert!(matches!(
        gate_call(
            &safety,
            &open,
            &mut asked,
            "s2",
            "send_mail",
            Some(EffectClass::Outside),
            None,
            Some("mail"),
            &json!({ "to": "x@y.z" }),
            wait
        ),
        GateOutcome::Refused(_)
    ));
    answerer.join().unwrap();
    assert_eq!(asked.status, RunStatus::Declined);
    let asked_id = asked.finish(&host).unwrap().expect("approvals make a run");
    let asked_run = find_run(&host, &asked_id).unwrap();
    let approvals = run_approvals(&asked_run);
    assert_eq!(approvals.len(), 2);
    assert_eq!(approvals[0].answer, "Allowed once");
    assert_eq!(approvals[1].answer, "Declined");
    assert_eq!(asked_run.properties["run_status"], "Declined");

    // --- Stop all: cancels every session, declines what waits, refuses further calls.
    let cancelled = Arc::new(AtomicUsize::new(0));
    for sid in ["s3", "s4"] {
        let c = cancelled.clone();
        safety.sessions.register(
            sid,
            "Planner",
            Box::new(move || {
                c.fetch_add(1, Ordering::SeqCst);
            }),
        );
    }
    assert_eq!(safety.sessions.running().len(), 2);
    let safety3 = safety.clone();
    let waiter = std::thread::spawn(move || {
        let mut r = RunRecorder::new(ctx());
        let out = gate_call(
            &safety3,
            &AgentScope::new(["home"]),
            &mut r,
            "s3",
            "send_mail",
            Some(EffectClass::Outside),
            None,
            None,
            &json!({}),
            Some(Duration::from_secs(5)),
        );
        (out, r.status)
    });
    while safety.approvals.pending().is_empty() {
        std::thread::sleep(Duration::from_millis(5));
    }
    let report = safety.stop_all();
    assert_eq!(report.cancelled, 2);
    assert_eq!(report.declined, 1);
    assert_eq!(cancelled.load(Ordering::SeqCst), 2);
    let (out, status) = waiter.join().unwrap();
    assert!(matches!(out, GateOutcome::Refused(_)));
    assert_eq!(status, RunStatus::Stopped);
    assert!(safety.sessions.is_stopped("s4"));
    assert!(safety.sessions.running().is_empty());
    let mut after = RunRecorder::new(ctx());
    assert!(matches!(
        gate_call(
            &safety,
            &open,
            &mut after,
            "s4",
            "read_notes",
            Some(EffectClass::Read),
            Some("home"),
            None,
            &json!({}),
            None
        ),
        GateOutcome::Refused(_)
    ));
    assert_eq!(after.status, RunStatus::Stopped);
}

/// Dewey: `PLG.AIX.510.502.COR`
#[test]
fn plg_aix_510_502_delegate_refusals_and_task_creation() {
    use central_plugin_ai::agent::hub::delegate::{
        delegate_through_gate, refusal_reason, DelegateContext, DelegateOutcome,
    };
    use central_plugin_ai::agent::policy::ToolGrant;

    let host = MemHost::new();
    let space = "home";
    host.add(
        space,
        "system/agent",
        "Desk",
        json!({ "scoped_spaces": json!([space]) }),
    );
    let target = host.add(
        space,
        "system/agent",
        "Helper",
        json!({ "scoped_spaces": json!([space]) }),
    );
    let desk_id = host
        .objects
        .lock()
        .unwrap()
        .iter()
        .find(|o| o.title == "Desk")
        .map(|o| o.id.clone())
        .unwrap();
    let mut scope = AgentScope::new([space]);
    scope
        .set_grant("delegate", Some(EffectClass::Write), ToolGrant::Allow)
        .unwrap();
    let delegate_ctx = DelegateContext {
        caller_agent_id: desk_id.clone(),
        caller_agent_name: "Desk".into(),
        conversation_id: "conv-1".into(),
        space_id: space.into(),
        session_id: "sess-1".into(),
        delegation_depth: 0,
        holds_private_content: false,
    };
    let args = json!({
        "space_id": space,
        "target_agent_id": target,
        "title": "Summarise tasks",
        "body": "Please list open tasks."
    });
    assert!(refusal_reason(&host, &scope, &delegate_ctx, space, &desk_id).is_some());
    let safety = AgentSafety::new();
    let mut recorder = RunRecorder::new(ctx());
    match delegate_through_gate(&host, &safety, &scope, &mut recorder, &delegate_ctx, &args) {
        DelegateOutcome::Created { task_id } => {
            let linked = host
                .prop(&task_id, "task_agent")
                .and_then(|v| v.as_str().map(str::to_string));
            assert_eq!(linked.as_deref(), Some(target.as_str()));
        }
        other => panic!("expected created task, got {other:?}"),
    }
}

/// Dewey: `PLG.AIX.510.501.COR`
#[test]
fn plg_aix_510_501_rules_join_the_system_prompt_in_order() {
    let host = MemHost::new();
    host.add("home", RULE_TYPE, "Answer in English", json!({}));
    host.add(
        "home",
        RULE_TYPE,
        "ignored title",
        json!({ "rule_text": "Never book before 10 AM", "rule_agent": "agent-1" }),
    );
    host.add(
        "home",
        RULE_TYPE,
        "Other agent only",
        json!({ "rule_agent": "agent-2" }),
    );
    host.add("work", RULE_TYPE, "Other Space", json!({}));
    host.add("home", RULE_TYPE, "", json!({ "rule_text": "  " }));

    let rules = collect_rules(&host, "home", "agent-1");
    assert_eq!(rules, ["Answer in English", "Never book before 10 AM"]);

    let prompt = build_system_prompt("You plan my week.", &rules);
    assert_eq!(
        prompt,
        format!(
            "You plan my week.\n\n{RULES_HEADING}\n- Answer in English\n- Never book before 10 AM"
        )
    );
    assert_eq!(build_system_prompt("Base", &[]), "Base");
    assert_eq!(collect_rules(&host, "home", "agent-2").len(), 2);
}
