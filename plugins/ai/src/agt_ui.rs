//! Pepper HQ and Central Talk plugin windows (`plugins/ai/ui/agt/`).

use slint::{ComponentHandle, LogicalSize};

mod agt_workspace {
    #![allow(clippy::disallowed_types)]
    include!(concat!(env!("OUT_DIR"), "/workspace.rs"));
}

pub use agt_workspace::{AgtBridge, AgtCentralTalkHost, AgtWorkspaceHost, OutsideToolRow};

use std::cell::RefCell;
use std::rc::Rc;

use crate::agent::grants_ui;
use crate::agent::mcp_client::OfferedTool;
use crate::agent::outside_servers;
use crate::agent::policy::AgentScope;

/// Show the outside tools on the Outside tools card and wire its checkboxes to `scope`
/// (`AGT.OBJ.110.404.DSK`, #142). A click flips a row between Ask and Never, refreshes it, and
/// calls `on_change` so the caller can save the scope to the agent.
pub fn wire_outside_tools(
    window: &AgtWorkspaceHost,
    scope: Rc<RefCell<AgentScope>>,
    offered: Rc<Vec<OfferedTool>>,
    on_change: Rc<dyn Fn(&AgentScope)>,
) {
    push_outside_rows(window, &scope.borrow(), &offered);
    let weak = window.as_weak();
    window
        .global::<AgtBridge>()
        .on_toggle_outside_tool(move |name| {
            if let Some(window) = weak.upgrade() {
                let _ = grants_ui::toggle(&mut scope.borrow_mut(), name.as_str());
                push_outside_rows(&window, &scope.borrow(), &offered);
                on_change(&scope.borrow());
            }
        });
}

fn push_outside_rows(window: &AgtWorkspaceHost, scope: &AgentScope, offered: &[OfferedTool]) {
    use slint::{ModelRc, VecModel};
    let rows = grants_ui::rows(scope, offered);
    let model: Vec<OutsideToolRow> = rows
        .iter()
        .map(|r| OutsideToolRow {
            name: r.name.clone().into(),
            description: r.description.clone().into(),
            ask: r.ask(),
        })
        .collect();
    let bridge = window.global::<AgtBridge>();
    bridge.set_outside_tools(ModelRc::new(VecModel::from(model)));
    bridge.set_outside_summary(grants_ui::summary(&rows).into());
}

thread_local! {
    static CENTRAL_TALK_OPEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn set_central_talk_drawer_open(open: bool) {
    CENTRAL_TALK_OPEN.with(|flag| flag.set(open));
}

pub fn central_talk_drawer_open() -> bool {
    CENTRAL_TALK_OPEN.with(|flag| flag.get())
}

/// Bind the Outside tools card to the first Agent object (`AGT.OBJ.110.404.DSK`, #142). Its
/// grants load from that agent and each click saves them back to it. No outside servers are
/// connected yet, so the card lists no tools.
fn bind_outside_tools(window: &AgtWorkspaceHost) {
    let Some(plugin_host) = crate::voice::app::host_ctx::plugin_host() else {
        return;
    };
    let host = plugin_host.host_for(crate::voice::app::host_ctx::AI_PLUGIN_ID);
    let Some(agent) = grants_ui::first_agent(&host) else {
        return;
    };
    window
        .global::<AgtBridge>()
        .set_selected_agent_id(agent.id.clone().into());
    let scope = Rc::new(RefCell::new(grants_ui::load_scope(
        &agent,
        [agent.space_id.clone()],
    )));
    let agent_id = agent.id.clone();
    let connections = Rc::new(outside_servers::connect_from_settings(&host));
    let offered: Rc<Vec<OfferedTool>> = Rc::new(connections.offered.clone());
    let on_change: Rc<dyn Fn(&AgentScope)> = Rc::new(move |scope: &AgentScope| {
        // Keeps the outside server programs running while this window is open.
        let _ = &connections;
        let host = plugin_host.host_for(crate::voice::app::host_ctx::AI_PLUGIN_ID);
        if let Err(err) = grants_ui::save_scope(&host, &agent_id, scope) {
            eprintln!("could not save tool grants for {agent_id}: {err:?}");
        }
    });
    wire_outside_tools(window, scope, offered, on_change);
}

pub fn show_pepper_hq() {
    let Ok(window) = AgtWorkspaceHost::new() else {
        return;
    };
    window.window().set_size(LogicalSize::new(1440.0, 1080.0));
    bind_outside_tools(&window);
    window.global::<AgtBridge>().set_drawer_open(true);
    set_central_talk_drawer_open(true);
    crate::voice::app::wire_central_talk_voice_bridge(&window);
    let _ = window.show();
}

pub fn show_central_talk_window() {
    let Ok(window) = AgtCentralTalkHost::new() else {
        return;
    };
    window.global::<AgtBridge>().set_drawer_open(true);
    set_central_talk_drawer_open(true);
    crate::voice::app::wire_central_talk_voice_bridge_host(&window);
    let _ = window.show();
}

/// Shell `Alt+V` toggle (hands-free / listen) when Central Talk is focused in the main window.
pub fn shell_voice_ptt_toggle() {
    let ctrl = crate::voice::app::voice_controller();
    ctrl.toggle_hands_free_listen();
}
