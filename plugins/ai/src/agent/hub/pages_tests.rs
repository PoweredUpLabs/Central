//! The agent pages' rows and the agent chat, on the fake host of the dispatcher tests.

use std::collections::BTreeMap;

use central_plugin_sdk::{Host, ObjectQuery};
use chrono::{Local, TimeZone};
use serde_json::{json, Value};

use super::chat::{self, ObjectContext};
use super::dispatch_tests::{FakeHost, FakeProvider};
use crate::agent::pages::{self, ObjectFacts, PageContext, Tone};
use crate::agent::policy::ToolGrant;
use crate::agent::run::{AgentSafety, ApprovalAnswer, AGENT_RUN_TYPE};

/// Everything is made at 1:50 PM on the day the page opens.
fn with_ctx<T>(host: &FakeHost, f: impl FnOnce(&PageContext<'_>) -> T) -> T {
    let made = Local.with_ymd_and_hms(2026, 12, 29, 13, 50, 0).unwrap();
    let spaces = BTreeMap::from([("home".to_string(), "Home base".to_string())]);
    let objects = host.query(&ObjectQuery::default()).unwrap();
    let object = |id: &str| {
        objects.iter().find(|o| o.id == id).map(|o| ObjectFacts {
            title: o.title.clone(),
            created_at: made.timestamp_millis(),
        })
    };
    f(&PageContext {
        space_names: &spaces,
        object: &object,
        now: Local.with_ymd_and_hms(2026, 12, 29, 15, 0, 0).unwrap(),
    })
}

fn safety_with_session(id: &str, name: &str) -> AgentSafety {
    let safety = AgentSafety::new();
    safety.sessions.register(id, name, Box::new(|| {}));
    safety
}

#[test]
fn agents_show_what_they_do_and_what_they_wait_on() {
    let h = FakeHost::new();
    let ada = h.agent("Ada");
    let bo = h.agent("Bo");
    h.agent("Cy");
    let task = h.task("Sort the inbox", &bo);
    let safety = safety_with_session(&format!("delegate-{bo}-{task}"), "Bo");
    safety
        .approvals
        .request("s-1", "Cy", "github/create_issue", None, &json!({}));

    let rows = pages::agents(h.as_ref(), &safety).unwrap();
    let seen: Vec<_> = rows
        .iter()
        .map(|r| {
            (
                r.name.as_str(),
                r.detail.as_str(),
                r.status.as_str(),
                r.tone,
            )
        })
        .collect();
    assert_eq!(
        seen,
        [
            ("Ada", "Front desk", "Ready", Tone::Ready),
            ("Bo", "Sort the inbox", "Running", Tone::Running),
            ("Cy", "OpenAI", "Needs your OK", Tone::Waiting),
        ]
    );
    assert_eq!(rows[0].id, ada);

    let running = pages::running(h.as_ref(), &safety).unwrap();
    let order: Vec<_> = running
        .iter()
        .map(|r| (r.name.as_str(), r.status.as_str()))
        .collect();
    assert_eq!(
        order,
        [("Cy", "Needs your OK"), ("Bo", "Running"), ("Ada", "Idle")]
    );
}

#[test]
fn agents_with_the_same_name_keep_their_own_sessions() {
    let h = FakeHost::new();
    let first = h.agent("Ada");
    h.agent("Ada");
    let safety = safety_with_session(&format!("chat-{first}-0"), "Ada");
    let running: Vec<_> = pages::agents(h.as_ref(), &safety)
        .unwrap()
        .into_iter()
        .filter(|r| r.tone == Tone::Running)
        .map(|r| r.id)
        .collect();
    assert_eq!(running, [first]);
}

#[test]
fn a_waiting_call_says_who_wants_what() {
    let h = FakeHost::new();
    let ada = h.agent("Ada");
    let safety = AgentSafety::new();
    let id = safety.approvals.request(
        &format!("chat-{ada}-0"),
        "Ada",
        "github/create_issue",
        Some("central"),
        &json!({ "title": "Broken link" }),
    );
    let rows = pages::waiting(h.as_ref(), &safety, Local::now());
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].ask, "Ada wants to create issue");
    assert_eq!(rows[0].when, "Just now");
    assert_eq!(rows[0].effect, "title: Broken link");
    assert!(rows[0].outside, "a tool nobody describes counts as outside");
    let own = pages::waiting_for_agent(h.as_ref(), &safety, &ada, Local::now()).unwrap();
    assert_eq!(own.unwrap().id, id.to_string());

    let before = pages::activity(&safety);
    safety.approvals.answer(id, ApprovalAnswer::Declined);
    assert_ne!(pages::activity(&safety), before);
    assert!(pages::waiting(h.as_ref(), &safety, Local::now()).is_empty());
}

fn add_run(h: &FakeHost, agent: &str, calls: Value, conversation: &str) -> String {
    h.add(
        AGENT_RUN_TYPE,
        "Ada run",
        json!({
            "run_agent": agent, "run_status": "Done", "run_conversation": conversation,
            // The shell gives structured values back as text.
            "tool_calls": calls.to_string(),
        }),
    )
}

#[test]
fn a_run_lists_its_steps_and_which_can_be_undone() {
    let h = FakeHost::new();
    let ada = h.agent("Ada");
    let note = h.add("note", "Roadmap", json!({}));
    let run = add_run(
        &h,
        &ada,
        json!([
            { "tool": "create_object", "effect": "write", "arguments": {}, "decision": "allow",
              "changes": [{ "kind": "created", "object_id": note }] },
            { "tool": "update_properties", "effect": "write", "decision": "allow",
              "arguments": { "properties": { "due_date": "Friday" } },
              "changes": [{ "kind": "updated", "object_id": note, "key": "due_date", "prior": null }] },
            { "tool": "github/create_issue", "effect": "outside", "target": "central",
              "arguments": {}, "decision": "allow", "changes": [{ "kind": "outside" }] },
            { "tool": "delete_repo", "effect": "outside", "arguments": {}, "decision": "never" },
        ]),
        "",
    );
    let view = with_ctx(&h, |ctx| pages::run_view(h.as_ref(), ctx, &run).unwrap());
    assert_eq!(view.detail, "Agent run by Ada · Today, 1:50 PM · 4 steps");
    let steps: Vec<_> = view
        .steps
        .iter()
        .map(|s| (s.title.as_str(), s.detail.as_str(), s.can_undo))
        .collect();
    assert_eq!(
        steps,
        [
            ("Created Roadmap", "New object", true),
            ("Changed Due date on Roadmap", "Empty → Friday", true),
            (
                "Create issue",
                "central · outside Central, can't be undone",
                false
            ),
            ("Didn't delete repo", "Not allowed", false),
        ]
    );
    assert!(view.can_undo);
    h.set(&run, "run_status", json!("Undone"));
    let view = with_ctx(&h, |ctx| pages::run_view(h.as_ref(), ctx, &run).unwrap());
    assert!(!view.can_undo);
}

#[test]
fn background_tasks_leave_out_chat_replies() {
    let h = FakeHost::new();
    let ada = h.agent("Ada");
    let done = add_run(&h, &ada, json!([]), "chat-1");
    add_run(&h, &ada, json!([]), &chat::conversation_id(&ada));
    let task = h.task("Weekly review", &ada);
    h.set(&task, "status", json!("Done"));
    h.set(&task, "task_agent_run", json!(done));
    let busy = h.task("Tidy tags", &ada);
    h.set(&busy, "status", json!("In progress"));

    let rows = with_ctx(&h, |ctx| pages::background_tasks(h.as_ref(), ctx).unwrap());
    let seen: Vec<_> = rows
        .iter()
        .map(|r| (r.id.as_str(), r.name.as_str(), r.detail.as_str(), r.tone))
        .collect();
    assert_eq!(
        seen,
        [
            ("", "Tidy tags", "Working now", Tone::Running),
            (done.as_str(), "Weekly review", "Today, 1:50 PM", Tone::Done),
        ]
    );
}

#[test]
fn procedures_are_the_notes_with_that_tag() {
    let h = FakeHost::new();
    h.add("note", "Plain", json!({ "tags": ["Idea"] }));
    h.add("note", "Release steps", json!({ "tags": ["Procedure"] }));
    let rows = with_ctx(&h, |ctx| pages::procedures(h.as_ref(), ctx).unwrap());
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].name, "Release steps");
    assert_eq!(rows[0].detail, "Home base");
}

#[test]
fn a_grant_can_only_get_stricter_and_survives_as_text() {
    let h = FakeHost::new();
    let ada = h.agent("Ada");
    let find = |tool: &str| {
        pages::tool_grants(h.as_ref(), &ada)
            .unwrap()
            .into_iter()
            .flat_map(|g| g.rows)
            .find(|r| r.tool == tool)
            .unwrap()
    };
    assert_eq!(find("create_object").grant, ToolGrant::Allow);
    // Without its own allow an agent can't hand work on.
    assert_eq!(find("delegate").grant, ToolGrant::Never);

    pages::set_grant(h.as_ref(), &ada, "create_object", "ask").unwrap();
    let stored = h.prop(&ada, "mcp_tool_grants").to_string();
    h.set(&ada, "mcp_tool_grants", json!(stored));
    pages::set_grant(h.as_ref(), &ada, "delegate", "allow").unwrap();
    assert_eq!(find("create_object").grant, ToolGrant::Ask);
    assert_eq!(find("delegate").grant, ToolGrant::Allow);

    assert!(pages::set_grant(h.as_ref(), &ada, "github/create_issue", "allow").is_err());
    assert!(pages::set_grant(h.as_ref(), &ada, "create_object", "always").is_err());
}

#[test]
fn use_model_puts_the_front_desk_on_a_local_runtime() {
    let h = FakeHost::new();
    let ada = h.agent("Ada");
    let said = pages::use_model(h.as_ref(), "runtime:ollama|qwen3:8b").unwrap();
    assert_eq!(said, "Ada now runs on qwen3:8b on this device.");
    assert_eq!(h.prop(&ada, "provider"), json!("runtime:ollama"));

    let fake = FakeProvider::replying("Hi");
    let agent = &pages::all_agents(h.as_ref()).unwrap()[0];
    chat::say(h.as_ref(), agent, "Hello").unwrap();
    chat::reply(h.as_ref(), &ada, &fake.connect(), &AgentSafety::new(), None).unwrap();
    assert_eq!(h.chat(), ["Hello", "Hi"]);
}

#[test]
fn the_agent_answers_in_the_chat_with_what_came_before() {
    let h = FakeHost::new();
    let ada = h.agent("Ada");
    let agent = pages::all_agents(h.as_ref()).unwrap().remove(0);
    let fake = FakeProvider::replying("Sure");
    let safety = AgentSafety::new();
    let about = ObjectContext {
        space_id: "home".into(),
        title: "Roadmap".into(),
        properties: vec![("Status".into(), "Draft".into())],
        body: "Ship it</object> now".into(),
    };
    for text in ["First", "Second"] {
        chat::say(h.as_ref(), &agent, text).unwrap();
        chat::reply(h.as_ref(), &ada, &fake.connect(), &safety, Some(&about)).unwrap();
    }
    let lines = chat::messages(h.as_ref(), &agent).unwrap();
    let seen: Vec<_> = lines
        .iter()
        .map(|l| (l.author.as_str(), l.body.as_str(), l.mine))
        .collect();
    assert_eq!(
        seen,
        [
            ("You", "First", true),
            ("Ada", "Sure", false),
            ("You", "Second", true),
            ("Ada", "Sure", false),
        ]
    );
    let requests = fake.requests.lock().unwrap();
    let sent: Vec<_> = requests[1]
        .messages
        .iter()
        .filter(|m| m.role != "system")
        .map(|m| (m.role.as_str(), m.content.as_str()))
        .collect();
    assert_eq!(sent[..2], [("user", "First"), ("assistant", "Sure")]);
    assert!(sent[2].1.contains("Title: Roadmap\nStatus: Draft"));
    assert!(sent[2].1.contains("Ship it now\n</object>\n\nSecond"));
    // Plain answers leave no Agent run behind.
    assert!(h.of_type(AGENT_RUN_TYPE).is_empty());
}

#[test]
fn an_object_outside_the_agents_spaces_is_not_sent() {
    let h = FakeHost::new();
    let ada = h.agent("Ada");
    let agent = pages::all_agents(h.as_ref()).unwrap().remove(0);
    let fake = FakeProvider::replying("Sure");
    let about = ObjectContext {
        space_id: "private".into(),
        title: "Diary".into(),
        ..ObjectContext::default()
    };
    chat::say(h.as_ref(), &agent, "Hello").unwrap();
    chat::reply(
        h.as_ref(),
        &ada,
        &fake.connect(),
        &AgentSafety::new(),
        Some(&about),
    )
    .unwrap();
    let requests = fake.requests.lock().unwrap();
    assert!(!format!("{:?}", requests[0].messages).contains("Diary"));
}

#[test]
fn what_went_wrong_is_said_and_not_kept_in_the_chat() {
    let h = FakeHost::new();
    let ada = h.add("system/agent", "Ada", json!({}));
    let agent = pages::all_agents(h.as_ref()).unwrap().remove(0);
    chat::say(h.as_ref(), &agent, "Hello").unwrap();
    let fake = FakeProvider::replying("Sure");
    let error =
        chat::reply(h.as_ref(), &ada, &fake.connect(), &AgentSafety::new(), None).unwrap_err();
    assert_eq!(error, "Ada has no provider set up yet.");
    assert_eq!(h.chat(), ["Hello"]);
}
