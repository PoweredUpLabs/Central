//! Wires the sprint 21 marks launcher to the real editor marks toolbar (sprint 45).
//!
//! The demo chrome workspace is no longer installed here. Rebound tests drive
//! `BlockDoc` through `UiIntent::Editor`. Non-rebound sprint-21 surface tests
//! install chrome themselves from the test crate.

use std::time::Duration;

use slint::{ComponentHandle, SharedString, Timer, TimerMode};

use crate::{CentralUiBridge, CentralWin11Shell, Sprint21Session};

pub use editor_block::collection_titles;

/// Installs the marks launcher. Opens the real marks toolbar instead of the demo chrome.
pub fn install_sprint21(window: &CentralWin11Shell, _collections: &[String]) {
    let session = window.global::<Sprint21Session>();
    // Keep the legacy overlay closed; the launcher still toggles `surface-open`,
    // and the timer below redirects that into the real marks toolbar.
    session.set_surface_open(false);
    session.set_suppress(false);
    session.set_block_text(SharedString::from(""));
    session.set_description_text(SharedString::from(""));
    session.set_title_text(SharedString::from(""));
    session.set_undo_value(SharedString::from("idle"));
    session.set_indent_value(SharedString::from("idle"));
    session.set_marks_value(SharedString::from("idle"));

    let window_handle = window.as_weak();
    session.on_apply(move |_command| {
        let Some(window) = window_handle.upgrade() else {
            return;
        };
        let bridge = window.global::<CentralUiBridge>();
        bridge.set_marks_toolbar_open(true);
        let session = window.global::<Sprint21Session>();
        session.set_marks_value(SharedString::from("toolbar:open"));
        session.set_surface_open(false);
    });

    // Sprint21MarksLauncher sets surface-open=true in Slint; redirect to the real toolbar.
    let window_handle = window.as_weak();
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_millis(32), move || {
        let Some(window) = window_handle.upgrade() else {
            return;
        };
        let session = window.global::<Sprint21Session>();
        if session.get_surface_open() {
            session.set_surface_open(false);
            let bridge = window.global::<CentralUiBridge>();
            bridge.set_marks_toolbar_open(true);
            session.set_marks_value(SharedString::from("toolbar:open"));
        }
    });
    // Leak the timer for the lifetime of the process / test window.
    std::mem::forget(timer);
}
