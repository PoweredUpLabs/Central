//! Desktop shell window sizing (`SHL.ENT.020.001.DSK`).
//!
//! Slint `preferred-width` / `preferred-height` on a `Window` become winit max inner
//! sizes on Windows, which locked the shell to 1680×920 (CNTRL-B-007). The live app
//! sets the initial logical size here instead; min sizes stay on `CentralShell` in Slint.

use slint::{ComponentHandle, LogicalSize};

use crate::CentralShell;

/// Default first-show width in logical pixels (`CentralTokens.shell-default-width`).
pub const SHELL_INITIAL_WIDTH: f32 = 1680.0;
/// Default first-show height in logical pixels (`CentralTokens.shell-default-height`).
pub const SHELL_INITIAL_HEIGHT: f32 = 920.0;

/// Sets the shell window's initial logical size without imposing a resize cap.
pub fn apply_shell_initial_window_size(window: &CentralShell) {
    window
        .window()
        .set_size(LogicalSize::new(SHELL_INITIAL_WIDTH, SHELL_INITIAL_HEIGHT));
}

/// The window buttons and dragging of the shell's own title bar.
pub fn wire_title_bar(window: &CentralShell) {
    use slint::winit_030::WinitWindowAccessor;

    let weak = window.as_weak();
    window.on_drag_window(move || {
        if let Some(window) = weak.upgrade() {
            window.window().with_winit_window(|winit| {
                if let Err(err) = winit.drag_window() {
                    tracing::warn!("could not move the window: {err}");
                }
            });
        }
    });
    let weak = window.as_weak();
    window.on_minimize_window(move || {
        if let Some(window) = weak.upgrade() {
            window.window().set_minimized(true);
        }
    });
    let weak = window.as_weak();
    window.on_toggle_maximize_window(move || {
        if let Some(window) = weak.upgrade() {
            let full = window.window().is_maximized();
            window.window().set_maximized(!full);
        }
    });
    window.on_close_window(|| {
        let _ = slint::quit_event_loop();
    });
}
