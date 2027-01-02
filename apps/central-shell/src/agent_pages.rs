//! Puts the AI plugin's pages on the canvas and its chat in the right side rail (#948).
//!
//! `central_plugin_ai::agent::pages` reads and changes everything; this file asks it off the
//! UI thread and copies the answer into [`AgentPagesBridge`].

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use central_plugin_ai::agent::hub::chat::{self, ObjectContext};
use central_plugin_ai::agent::hub::runner;
use central_plugin_ai::agent::pages::{self, ObjectFacts, PageContext, Tone};
use central_plugin_ai::agent::run::{undo_run, AgentSafety, ApprovalAnswer};
use central_plugin_ai::agent::runtime::RuntimeRegistry;
use central_plugin_ai::agt_ui::{agent_safety, hide_central_talk_window, show_central_talk_window};
use central_plugin_sdk::registry::PluginHost;
use central_plugin_sdk::{Host, ObjectQuery};
use db_core::VaultManager;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::plugins::PluginRuntime;
use crate::{
    AgentGrantGroup, AgentGrantRow, AgentMessageRow, AgentModelRow, AgentPageRow, AgentPagesBridge,
    AgentStepRow, AgentTone, AgentWaitingRow, CentralShell, CentralUiBridge, PluginUiBridge,
};

const AI_PLUGIN: &str = "central-plugin-ai";
/// The rail needs this much window, like the properties panel it stands in for.
const RAIL_MIN_WIDTH: f32 = 760.0;

#[derive(Default)]
struct State {
    /// Pages behind the one that shows, for Back.
    back: Vec<(String, String)>,
    /// The page that shows and the object it is about.
    page: String,
    id: String,
    /// Counts reads, so a slow one never overwrites a newer one.
    reads: u64,
    /// [`pages::activity`] and the object beside the chat, as last read.
    seen: (String, String),
    /// Agents that are writing a reply.
    replying: BTreeSet<String>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn with_state<T>(f: impl FnOnce(&mut State) -> T) -> T {
    STATE.with(|state| f(&mut state.borrow_mut()))
}

/// One read of the page that shows.
#[derive(Default)]
struct Loaded {
    agents: Option<Vec<pages::Row>>,
    tasks: Option<Vec<pages::Row>>,
    running: Option<Vec<pages::Row>>,
    waiting: Option<Vec<pages::Waiting>>,
    memory: Option<Vec<pages::Row>>,
    run: Option<pages::RunView>,
    grants: Option<Vec<pages::GrantGroup>>,
    agent: Option<pages::Row>,
    messages: Option<Vec<chat::ChatLine>>,
    chat_waiting: Option<Option<pages::Waiting>>,
    error: Option<String>,
}

/// The parts of the shell a read needs, without the window.
#[derive(Clone, Copy)]
struct Source(&'static PluginRuntime);

impl Source {
    fn with_vault<T>(self, f: impl FnOnce(&VaultManager) -> T) -> Option<T> {
        let vault = self.0.backend().connected_vault()?;
        let guard = vault
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        Some(f(&guard))
    }

    fn context<T>(self, f: impl FnOnce(&PageContext<'_>) -> T) -> T {
        let space_names: BTreeMap<String, String> = self
            .with_vault(|v| v.list_spaces().unwrap_or_default())
            .unwrap_or_default()
            .into_iter()
            .map(|s| (s.space_id, s.name))
            .collect();
        let object = |id: &str| {
            let doc = self.with_vault(|v| v.get_object(id).ok().flatten())??;
            Some(ObjectFacts {
                title: doc.title().to_string(),
                created_at: doc.created_at,
            })
        };
        f(&PageContext {
            space_names: &space_names,
            object: &object,
            now: chrono::Local::now(),
        })
    }

    /// The open object as the AI plugin may read it: only when its own grants find it, and
    /// never a private property.
    fn object(self, host: &dyn Host, id: &str) -> Option<ObjectContext> {
        if id.is_empty() {
            return None;
        }
        let (space_id, type_key, body) = self.with_vault(|v| {
            let doc = v.get_object(id).ok().flatten()?;
            let body: Vec<String> = db_core::search::plain_blocks(&doc)
                .into_iter()
                .map(|b| b.text)
                .collect();
            Some((
                doc.space_id.clone(),
                doc.object_type.canonical_name().to_string(),
                body.join("\n"),
            ))
        })??;
        let query = ObjectQuery::of_type(type_key).in_space(&space_id);
        let found = host.query(&query).ok()?.into_iter().find(|o| o.id == id)?;
        Some(ObjectContext {
            space_id,
            title: found.title,
            properties: found
                .properties
                .into_iter()
                .filter(|(key, _)| key != "body" && key != "title")
                .map(|(key, value)| match value {
                    serde_json::Value::String(text) => (key, text),
                    other => (key, other.to_string()),
                })
                .collect(),
            body,
        })
    }
}

fn read(source: Source, host: &dyn Host, page: &str, id: &str) -> Loaded {
    let safety = agent_safety();
    let mut out = Loaded::default();
    let result = source.context(|ctx| -> Result<(), central_plugin_sdk::HostError> {
        match page {
            "home" => {
                out.agents = Some(pages::agents(host, safety)?);
                out.tasks = Some(pages::background_tasks(host, ctx)?);
                out.waiting = Some(pages::waiting(host, safety, ctx.now));
                out.memory = Some(pages::procedures(host, ctx)?);
            }
            "waiting" => out.waiting = Some(pages::waiting(host, safety, ctx.now)),
            "running" => {
                out.running = Some(pages::running(host, safety)?);
                out.waiting = Some(pages::waiting(host, safety, ctx.now));
            }
            "run" => out.run = Some(pages::run_view(host, ctx, id)?),
            "grants" => {
                out.agent = Some(pages::agent_view(host, ctx, safety, id)?);
                out.grants = Some(pages::tool_grants(host, id)?);
            }
            "chat" => {
                out.agent = Some(pages::agent_view(host, ctx, safety, id)?);
                if let Some(agent) = pages::all_agents(host)?.iter().find(|a| a.id == id) {
                    out.messages = Some(chat::messages(host, agent)?);
                }
                out.chat_waiting = Some(pages::waiting_for_agent(host, safety, id, ctx.now)?);
            }
            _ => {}
        }
        Ok(())
    });
    out.error = result.err().map(|e| e.to_string());
    out
}

fn tone(tone: Tone) -> AgentTone {
    match tone {
        Tone::Ready => AgentTone::Ready,
        Tone::Running => AgentTone::Running,
        Tone::Waiting => AgentTone::Waiting,
        Tone::Done => AgentTone::Done,
        Tone::Idle => AgentTone::Idle,
        Tone::Failed => AgentTone::Failed,
    }
}

fn page_row(row: pages::Row) -> AgentPageRow {
    AgentPageRow {
        id: row.id.into(),
        name: row.name.into(),
        detail: row.detail.into(),
        initials: row.initials.into(),
        status: row.status.into(),
        tone: tone(row.tone),
    }
}

fn waiting_row(w: pages::Waiting) -> AgentWaitingRow {
    AgentWaitingRow {
        id: w.id.into(),
        agent: w.agent.into(),
        initials: w.initials.into(),
        when: w.when.into(),
        action: w.action.into(),
        ask: w.ask.into(),
        tool: w.tool.into(),
        target: w.target.into(),
        effect: w.effect.into(),
        outside: w.outside,
    }
}

fn model_row(m: pages::ModelRow) -> AgentModelRow {
    AgentModelRow {
        id: m.id.into(),
        name: m.name.into(),
        detail: m.detail.into(),
        active: m.active,
        can_use: m.can_use,
    }
}

fn grant_group(group: pages::GrantGroup) -> AgentGrantGroup {
    let rows = group.rows.into_iter().map(|g| AgentGrantRow {
        tool: g.tool.into(),
        title: g.title.into(),
        detail: g.detail.into(),
        grant: g.grant.as_str().into(),
        choices: rows_of(g.choices, |c| c.as_str().into()),
    });
    AgentGrantGroup {
        title: group.title.into(),
        rows: ModelRc::new(VecModel::from(rows.collect::<Vec<_>>())),
    }
}

fn rows_of<T, R: Clone + 'static>(
    rows: impl IntoIterator<Item = T>,
    f: impl Fn(T) -> R,
) -> ModelRc<R> {
    ModelRc::new(VecModel::from(rows.into_iter().map(f).collect::<Vec<_>>()))
}

fn apply(window: &CentralShell, loaded: Loaded) {
    let bridge = window.global::<AgentPagesBridge>();
    if let Some(rows) = loaded.agents {
        bridge.set_agents(rows_of(rows, page_row));
    }
    if let Some(rows) = loaded.tasks {
        bridge.set_tasks(rows_of(rows, page_row));
    }
    if let Some(rows) = loaded.running {
        bridge.set_running(rows_of(rows, page_row));
    }
    if let Some(rows) = loaded.waiting {
        bridge.set_waiting(rows_of(rows, waiting_row));
    }
    if let Some(rows) = loaded.memory {
        bridge.set_memory(rows_of(rows, page_row));
    }
    if let Some(run) = loaded.run {
        bridge.set_run_title(run.title.into());
        bridge.set_run_detail(run.detail.into());
        bridge.set_run_status(run.status.into());
        bridge.set_run_tone(tone(run.tone));
        bridge.set_run_can_undo(run.can_undo);
        bridge.set_run_steps(rows_of(run.steps, |s| AgentStepRow {
            title: s.title.into(),
            detail: s.detail.into(),
            icon: s.icon.into(),
            can_undo: s.can_undo,
        }));
    }
    if let Some(groups) = loaded.grants {
        bridge.set_grants(rows_of(groups, grant_group));
    }
    if let Some(agent) = loaded.agent {
        if bridge.get_page() == "chat" {
            bridge.set_page_title(agent.name.as_str().into());
        }
        bridge.set_agent_id(agent.id.into());
        bridge.set_agent_name(agent.name.into());
        bridge.set_agent_initials(agent.initials.into());
        bridge.set_agent_detail(agent.detail.into());
        bridge.set_agent_status(agent.status.into());
        bridge.set_agent_tone(tone(agent.tone));
    }
    if let Some(lines) = loaded.messages {
        bridge.set_messages(rows_of(lines, |l| AgentMessageRow {
            author: l.author.into(),
            body: l.body.into(),
            mine: l.mine,
        }));
    }
    if let Some(row) = loaded.chat_waiting {
        bridge.set_chat_waiting(rows_of(row, waiting_row));
    }
    if let Some(error) = loaded.error {
        bridge.set_notice(error.into());
    }
}

/// The page that shows and its object; the chat rail counts as its agent's chat page.
fn showing(window: &CentralShell) -> Option<(String, String)> {
    let bridge = window.global::<AgentPagesBridge>();
    if bridge.get_page().is_empty() {
        let agent = bridge.get_agent_id().to_string();
        return (bridge.get_rail_open() && !agent.is_empty()).then(|| ("chat".into(), agent));
    }
    Some(with_state(|s| (s.page.clone(), s.id.clone())))
}

/// The object the chat rail stands beside.
fn object_beside(window: &CentralShell) -> String {
    let agents = window.global::<AgentPagesBridge>();
    let bridge = window.global::<CentralUiBridge>();
    if agents.get_page().is_empty()
        && agents.get_rail_open()
        && bridge.get_active_view_mode() == "object_editor"
    {
        bridge.get_active_object().id.to_string()
    } else {
        String::new()
    }
}

/// Reads the page that shows again.
fn reload(window: &CentralShell, runtime: &'static PluginRuntime) {
    let Some((page, id)) = showing(window) else {
        return;
    };
    let bridge = window.global::<AgentPagesBridge>();
    let beside = object_beside(window);
    let ticket = with_state(|s| {
        s.reads += 1;
        s.seen = (pages::activity(agent_safety()), beside.clone());
        bridge.set_replying(page == "chat" && s.replying.contains(&id));
        s.reads
    });
    let current = move || with_state(|s| s.reads == ticket);
    let weak = window.as_weak();
    if page == "models" {
        // Asks the local runtimes over the network, so not on the plugin worker.
        bridge.set_loading(true);
        std::thread::spawn(move || {
            let host = runtime.host().host_for(AI_PLUGIN);
            let models = pages::local_models(&host, &RuntimeRegistry::with_builtins());
            let _ = weak.upgrade_in_event_loop(move |window| {
                if !current() {
                    return;
                }
                let bridge = window.global::<AgentPagesBridge>();
                bridge.set_loading(false);
                match models {
                    Ok(rows) => bridge.set_models(rows_of(rows, model_row)),
                    Err(e) => bridge.set_notice(e.to_string().into()),
                }
            });
        });
        return;
    }
    bridge.set_loading(false);
    runtime.worker().run_then(
        move |host| {
            let host = host.host_for(AI_PLUGIN);
            let source = Source(runtime);
            let mut loaded = read(source, &host, &page, &id);
            if let (Some(agent), Some(object)) =
                (loaded.agent.as_mut(), source.object(&host, &beside))
            {
                if agent_may_read(&host, &agent.id, &object.space_id) {
                    agent.detail = format!("Reading {}", titled(&object.title));
                }
            }
            loaded
        },
        move |loaded| {
            if let Some(window) = weak.upgrade().filter(|_| current()) {
                apply(&window, loaded);
            }
        },
    );
}

fn titled(title: &str) -> &str {
    if title.trim().is_empty() {
        "Untitled"
    } else {
        title
    }
}

fn agent_may_read(host: &dyn Host, agent_id: &str, space_id: &str) -> bool {
    pages::all_agents(host)
        .unwrap_or_default()
        .iter()
        .any(|a| a.id == agent_id && chat::may_read_space(a, space_id))
}

fn clear_page(bridge: &AgentPagesBridge<'_>, page: &str) {
    match page {
        "run" => {
            bridge.set_run_title(SharedString::default());
            bridge.set_run_detail(SharedString::default());
            bridge.set_run_status(SharedString::default());
            bridge.set_run_can_undo(false);
            bridge.set_run_steps(ModelRc::default());
        }
        "chat" | "grants" => {
            bridge.set_agent_name(SharedString::default());
            bridge.set_agent_initials(SharedString::default());
            bridge.set_agent_detail(SharedString::default());
            bridge.set_agent_status(SharedString::default());
            bridge.set_messages(ModelRc::default());
            bridge.set_chat_waiting(ModelRc::default());
            bridge.set_grants(ModelRc::default());
        }
        _ => {}
    }
}

/// Shows a page: home, waiting, running, run, models, grants or chat. "back" returns to the
/// one before it, or to what the canvas held before the agent pages opened.
pub fn open(window: &CentralShell, runtime: &'static PluginRuntime, page: &str, id: &str) {
    let bridge = window.global::<AgentPagesBridge>();
    let was_open = !bridge.get_page().is_empty();
    if page == "back" {
        match with_state(|s| s.back.pop()) {
            Some((page, id)) => show(window, runtime, &page, &id),
            None => {
                close(window);
                let shell = window.global::<CentralUiBridge>();
                if shell.get_active_view_mode() == "agent_chat" {
                    shell.invoke_navigate_back();
                }
            }
        }
        return;
    }
    let same = with_state(|s| {
        let same = was_open && s.page == page && s.id == id;
        if !was_open || page == "home" {
            s.back.clear();
        } else if !same {
            s.back.push((s.page.clone(), s.id.clone()));
        }
        same
    });
    if !same {
        show(window, runtime, page, id);
    }
}

fn show(window: &CentralShell, runtime: &'static PluginRuntime, page: &str, id: &str) {
    let bridge = window.global::<AgentPagesBridge>();
    with_state(|s| {
        s.page = page.to_string();
        s.id = id.to_string();
    });
    if bridge.get_rail_open() {
        close_rail(window, runtime);
    }
    clear_page(&bridge, page);
    if page == "run" {
        bridge.set_run_id(id.into());
    }
    if matches!(page, "chat" | "grants") {
        bridge.set_agent_id(id.into());
    }
    bridge.set_notice(SharedString::default());
    bridge.set_page_title("Agents Central".into());
    bridge.set_page(page.into());
    reload(window, runtime);
}

fn close(window: &CentralShell) {
    window
        .global::<AgentPagesBridge>()
        .set_page(SharedString::default());
    with_state(|s| s.back.clear());
}

/// AI was switched off: nothing of it stays on the screen.
pub fn close_all(window: &CentralShell) {
    let bridge = window.global::<AgentPagesBridge>();
    if !bridge.get_page().is_empty() {
        close(window);
    }
    if window.global::<PluginUiBridge>().get_central_talk_open() {
        window
            .global::<PluginUiBridge>()
            .set_central_talk_open(false);
        close_talk(window);
    }
}

/// Ask Central Agent: the chat beside the open object when the window has room for it, else
/// Central Talk's own window.
pub fn open_talk(window: &CentralShell, runtime: &'static PluginRuntime) {
    let shell = window.global::<CentralUiBridge>();
    let object = shell.get_active_object();
    let width = window
        .window()
        .size()
        .to_logical(window.window().scale_factor())
        .width;
    if shell.get_active_view_mode() != "object_editor"
        || object.id.is_empty()
        || width < RAIL_MIN_WIDTH
        || !window.global::<AgentPagesBridge>().get_page().is_empty()
    {
        show_central_talk_window();
        return;
    }
    let weak = window.as_weak();
    let space_id = object.space_id.to_string();
    runtime.worker().run_then(
        move |host| rail_agent(&host.host_for(AI_PLUGIN), &space_id),
        move |agent| {
            let Some(window) = weak.upgrade() else { return };
            // Closed again before the agent was found.
            if !window.global::<PluginUiBridge>().get_central_talk_open() {
                return;
            }
            let Some(agent) = agent else {
                show_central_talk_window();
                return;
            };
            let bridge = window.global::<AgentPagesBridge>();
            clear_page(&bridge, "chat");
            bridge.set_notice(SharedString::default());
            bridge.set_agent_id(agent.into());
            window
                .global::<CentralUiBridge>()
                .set_version_history_open(false);
            bridge.set_rail_open(true);
            reload(&window, runtime);
        },
    );
}

/// The front desk agent when it may read the object's Space, else the first agent that may.
fn rail_agent(host: &dyn Host, space_id: &str) -> Option<String> {
    let agents = pages::all_agents(host).ok()?;
    let desk = pages::front_desk(host, &agents)?;
    if chat::may_read_space(desk, space_id) {
        return Some(desk.id.clone());
    }
    agents
        .iter()
        .find(|a| chat::may_read_space(a, space_id))
        .or(Some(desk))
        .map(|a| a.id.clone())
}

pub fn close_talk(window: &CentralShell) {
    window.global::<AgentPagesBridge>().set_rail_open(false);
    hide_central_talk_window();
}

/// Closes the rail from its own button or because the canvas moved on. Goes through the
/// plugin's toggle, so the top bar button and the plugin agree that the chat is closed.
fn close_rail(window: &CentralShell, runtime: &'static PluginRuntime) {
    window.global::<AgentPagesBridge>().set_rail_open(false);
    let talk = window.global::<PluginUiBridge>();
    if talk.get_central_talk_open() {
        talk.invoke_run_plugin_command(
            AI_PLUGIN.into(),
            central_plugin_ai::chrome::CMD_CENTRAL_TALK_TOGGLE.into(),
        );
    } else {
        crate::plugin_ui::sync_all(window, runtime.host());
    }
}

/// Runs a change on the plugin worker, says what came of it and reads the page again.
fn change(
    window: &CentralShell,
    runtime: &'static PluginRuntime,
    job: impl FnOnce(&dyn Host) -> Result<String, String> + Send + 'static,
) {
    let weak = window.as_weak();
    runtime.worker().run_then(
        move |host: &PluginHost| job(&host.host_for(AI_PLUGIN)),
        move |result| {
            if let Some(window) = weak.upgrade() {
                window
                    .global::<AgentPagesBridge>()
                    .set_notice(result.unwrap_or_else(|e| e).into());
                reload(&window, runtime);
            }
        },
    );
}

/// Keeps the message, then has the agent answer it on a thread of its own.
fn send(window: &CentralShell, runtime: &'static PluginRuntime, text: String) {
    let bridge = window.global::<AgentPagesBridge>();
    let agent_id = bridge.get_agent_id().to_string();
    let text = text.trim().to_string();
    if text.is_empty() || agent_id.is_empty() || with_state(|s| s.replying.contains(&agent_id)) {
        return;
    }
    with_state(|s| s.replying.insert(agent_id.clone()));
    bridge.set_replying(true);
    bridge.set_notice(SharedString::default());
    let beside = object_beside(window);
    let weak = window.as_weak();
    std::thread::spawn(move || {
        let host = runtime.host().host_for(AI_PLUGIN);
        let said = pages::all_agents(&host)
            .and_then(|agents| match agents.iter().find(|a| a.id == agent_id) {
                Some(agent) => chat::say(&host, agent, &text),
                None => Err(central_plugin_sdk::HostError::NotFound(agent_id.clone())),
            })
            .map_err(|e| e.to_string());
        let refresh = weak.clone();
        let _ = refresh.upgrade_in_event_loop(move |window| reload(&window, runtime));
        let safety: &AgentSafety = agent_safety();
        let result = said.and_then(|()| {
            let object = Source(runtime).object(&host, &beside);
            chat::reply(
                &host,
                &agent_id,
                &runner::default_connect(),
                safety,
                object.as_ref(),
            )
        });
        let _ = weak.upgrade_in_event_loop(move |window| {
            with_state(|s| s.replying.remove(&agent_id));
            let bridge = window.global::<AgentPagesBridge>();
            if let (Err(e), true) = (result, bridge.get_agent_id() == agent_id.as_str()) {
                bridge.set_notice(e.into());
            }
            reload(&window, runtime);
        });
    });
}

fn answer(window: &CentralShell, runtime: &'static PluginRuntime, id: &str, allow: bool) {
    let answer = if allow {
        ApprovalAnswer::AllowOnce
    } else {
        ApprovalAnswer::Declined
    };
    if let Ok(id) = id.parse() {
        agent_safety().approvals.answer(id, answer);
    }
    reload(window, runtime);
}

pub fn wire(window: &CentralShell, runtime: &'static PluginRuntime) {
    let bridge = window.global::<AgentPagesBridge>();
    /// Hands each callback the window it belongs to.
    macro_rules! on {
        ($name:ident, |$window:ident $(, $arg:ident)*| $body:expr) => {{
            let weak = window.as_weak();
            bridge.$name(move |$($arg),*| {
                if let Some($window) = weak.upgrade() {
                    $body
                }
            });
        }};
    }
    on!(on_open, |window, page, id| open(
        &window, runtime, &page, &id
    ));
    on!(on_tick, |window| {
        let now = (pages::activity(agent_safety()), object_beside(&window));
        if with_state(|s| s.seen != now) {
            reload(&window, runtime);
        }
    });
    on!(on_stop_all, |window| {
        agent_safety().stop_all();
        window
            .global::<AgentPagesBridge>()
            .set_notice("All agents stopped.".into());
        reload(&window, runtime);
    });
    on!(on_answer, |window, id, allow| answer(
        &window, runtime, &id, allow
    ));
    on!(on_undo_run, |window, id| {
        let id = id.to_string();
        change(&window, runtime, move |host| {
            undo_run(host, &id)
                .map(|outcome| outcome.message())
                .map_err(|e| e.to_string())
        });
    });
    on!(on_use_model, |window, id| {
        let id = id.to_string();
        change(&window, runtime, move |host| {
            pages::use_model(host, &id).map_err(|e| e.to_string())
        });
    });
    on!(on_set_grant, |window, tool, grant| {
        let agent = window
            .global::<AgentPagesBridge>()
            .get_agent_id()
            .to_string();
        let (tool, grant) = (tool.to_string(), grant.to_string());
        change(&window, runtime, move |host| {
            pages::set_grant(host, &agent, &tool, &grant).map(|()| String::new())
        });
    });
    on!(on_send, |window, text| send(
        &window,
        runtime,
        text.to_string()
    ));
    on!(on_open_memory, |window, id| window
        .global::<CentralUiBridge>()
        .invoke_open_object(id));
    on!(on_close_rail, |window| close_rail(&window, runtime));
}
