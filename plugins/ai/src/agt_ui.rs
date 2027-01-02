//! Agents Central and Central Talk plugin windows (`plugins/ai/ui/agt/`).

use std::sync::OnceLock;

use slint::{ComponentHandle, LogicalSize};

use crate::agent::run::AgentSafety;

mod agt_workspace {
    #![allow(clippy::disallowed_types)]
    include!(concat!(env!("OUT_DIR"), "/workspace.rs"));
}

pub use agt_workspace::{AgtBridge, AgtCentralTalkHost, AgtWorkspaceHost};

thread_local! {
    static CENTRAL_TALK_OPEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static TALK_WINDOW: std::cell::RefCell<Option<AgtCentralTalkHost>> =
        const { std::cell::RefCell::new(None) };
}

static AGENT_SAFETY: OnceLock<AgentSafety> = OnceLock::new();

/// Shared approval queue and session registry (`AGT.RUN.510.401.COR`).
pub fn agent_safety() -> &'static AgentSafety {
    AGENT_SAFETY.get_or_init(AgentSafety::new)
}

/// Wire Stop all and approval answers to [`AgentSafety`]. UI state stays in [`AgtBridge`].
pub fn wire_agent_safety_bridge(window: &AgtWorkspaceHost) {
    wire_agent_safety_bridge_generic(window);
}

fn wire_agent_safety_bridge_generic<W>(window: &W)
where
    for<'a> AgtBridge<'a>: slint::Global<'a, W>,
    W: slint::ComponentHandle + 'static,
{
    let bridge = window.global::<AgtBridge>();
    let safety = agent_safety().clone();
    let weak = window.as_weak();
    bridge.on_stop_all({
        let safety = safety.clone();
        move || {
            let _report = safety.stop_all();
            if let Some(w) = weak.upgrade() {
                let b = w.global::<AgtBridge>();
                b.set_safety_banner("All agents stopped".into());
            }
        }
    });
}

pub fn set_central_talk_drawer_open(open: bool) {
    CENTRAL_TALK_OPEN.with(|flag| flag.set(open));
}

pub fn central_talk_drawer_open() -> bool {
    CENTRAL_TALK_OPEN.with(|flag| flag.get())
}

pub fn show_agent_cc() {
    let Ok(window) = AgtWorkspaceHost::new() else {
        return;
    };
    window.window().set_size(LogicalSize::new(1440.0, 1080.0));
    window.global::<AgtBridge>().set_drawer_open(true);
    set_central_talk_drawer_open(true);
    crate::voice::app::wire_central_talk_voice_bridge(&window);
    wire_agent_safety_bridge(&window);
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
    TALK_WINDOW.with(|slot| *slot.borrow_mut() = Some(window));
}

/// Closes the window [`show_central_talk_window`] opened, if it is still up.
pub fn hide_central_talk_window() {
    set_central_talk_drawer_open(false);
    if let Some(window) = TALK_WINDOW.with(|slot| slot.borrow_mut().take()) {
        let _ = window.hide();
    }
}

/// Shell `Alt+V` toggle (hands-free / listen) when Central Talk is focused in the main window.
pub fn shell_voice_ptt_toggle() {
    let ctrl = crate::voice::app::voice_controller();
    ctrl.toggle_hands_free_listen();
}
