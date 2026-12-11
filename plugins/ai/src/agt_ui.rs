//! Pepper HQ and Co-Pilot plugin windows (`plugins/ai/ui/agt/`).

use slint::{ComponentHandle, LogicalSize};

mod agt_workspace {
    #![allow(clippy::disallowed_types)]
    include!(concat!(env!("OUT_DIR"), "/workspace.rs"));
}

pub use agt_workspace::{AgtBridge, AgtCopilotHost, AgtWorkspaceHost};

thread_local! {
    static COPILOT_OPEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn set_copilot_drawer_open(open: bool) {
    COPILOT_OPEN.with(|flag| flag.set(open));
}

pub fn copilot_drawer_open() -> bool {
    COPILOT_OPEN.with(|flag| flag.get())
}

pub fn show_pepper_hq() {
    let Ok(window) = AgtWorkspaceHost::new() else {
        return;
    };
    window.window().set_size(LogicalSize::new(1440.0, 1080.0));
    window.global::<AgtBridge>().set_drawer_open(true);
    set_copilot_drawer_open(true);
    crate::voice::app::wire_copilot_voice_bridge(&window);
    let _ = window.show();
}

pub fn show_copilot_window() {
    let Ok(window) = AgtCopilotHost::new() else {
        return;
    };
    window.global::<AgtBridge>().set_drawer_open(true);
    set_copilot_drawer_open(true);
    crate::voice::app::wire_copilot_voice_bridge_copilot(&window);
    let _ = window.show();
}

/// Shell `Alt+V` toggle (hands-free / listen) when Co-Pilot is focused in the main window.
pub fn shell_voice_ptt_toggle() {
    let ctrl = crate::voice::app::voice_controller();
    ctrl.toggle_hands_free_listen();
}
