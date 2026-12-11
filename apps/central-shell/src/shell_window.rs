//! Desktop shell window sizing (`SHL.HST.020.001.DSK`).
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
