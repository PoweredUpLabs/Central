//! Pepper HQ and Central Talk plugin windows (`plugins/ai/ui/agt/`).

use slint::{ComponentHandle, LogicalSize};

mod agt_workspace {
    #![allow(clippy::disallowed_types)]
    include!(concat!(env!("OUT_DIR"), "/workspace.rs"));
}

pub use agt_workspace::{
    AgtBridge, AgtCentralTalkHost, AgtScheduleBridge, AgtWorkspaceHost, DeviceRow, ScheduleRow,
};

thread_local! {
    static CENTRAL_TALK_OPEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn set_central_talk_drawer_open(open: bool) {
    CENTRAL_TALK_OPEN.with(|flag| flag.set(open));
}

pub fn central_talk_drawer_open() -> bool {
    CENTRAL_TALK_OPEN.with(|flag| flag.get())
}

pub fn show_pepper_hq() {
    show_pepper_hq_with(None);
}

/// Pepper HQ with the vault's Schedules (#145) filled in when the caller could read them.
pub fn show_pepper_hq_with(schedules: Option<crate::schedule_ui::ScheduleView>) {
    let Ok(window) = AgtWorkspaceHost::new() else {
        return;
    };
    if let Some(view) = schedules {
        crate::schedule_ui::bind_schedules(&window, &view);
    }
    window.window().set_size(LogicalSize::new(1440.0, 1080.0));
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
