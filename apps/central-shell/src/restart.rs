//! Starting Central again, for example after signing out.
//!
//! The new copy must not run while this one still holds the single-instance socket
//! and the vault lock: on Linux and macOS it would hand its launch to this copy and
//! exit, and on any system it could find the vault already open. So it waits until
//! this copy is gone, seen as the end of its standard input.

use std::process::{Command, Stdio};

const AFTER_PARENT: &str = "CENTRAL_RESTART_AFTER_PARENT";

/// Starts a new copy of Central, with the same arguments, that carries on once this
/// process has exited. Quit the app after calling this.
pub(crate) fn restart_after_exit() -> std::io::Result<()> {
    let mut child = Command::new(std::env::current_exe()?)
        .args(std::env::args_os().skip(1))
        .env(AFTER_PARENT, "1")
        .stdin(Stdio::piped())
        .spawn()?;
    // Never closed here: the pipe closes when this process exits.
    std::mem::forget(child.stdin.take());
    Ok(())
}

/// Call first in `main`. In a copy started by [`restart_after_exit`], waits for the
/// copy that started it to exit; otherwise returns at once.
pub fn wait_for_previous_instance() {
    if std::env::var_os(AFTER_PARENT).is_some() {
        // An error also means there is nothing left to wait for.
        let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink());
        std::env::remove_var(AFTER_PARENT);
    }
}
