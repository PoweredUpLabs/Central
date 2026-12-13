//! Agent controls for the Sprint 25 test session (`AGT.CMD.210.204`, `210.205`, `210.206`,
//! `220.201`, `220.202` and `AGT.PRF.110.405`).
//!
//! `db-core` does not know these ids. It exposes a generic hook,
//! [`Sprint25Session::register_control`], and the AI plugin registers its controls
//! through it when it loads. Without the plugin the session still works; these ids then
//! return the "unknown sprint 25 id" error.

use db_core::sprint25::{SessionControl, Sprint25Session};

fn control(
    id: &str,
    label: fn(&Sprint25Session) -> Result<String, db_core::vault::VaultError>,
    act: fn(&mut Sprint25Session) -> Result<(), db_core::vault::VaultError>,
) -> SessionControl {
    SessionControl {
        id: id.to_string(),
        label,
        act,
    }
}

/// Registers the agent controls on `session`. Safe to call more than once.
pub fn register_agent_controls(session: &mut Sprint25Session) {
    session.register_control(control(
        "AGT.CMD.210.204.DSK",
        |s| s.runner_label(),
        |s| s.act_runner(),
    ));
    session.register_control(control(
        "AGT.CMD.210.205.DSK",
        |s| s.trace_label(),
        |s| s.act_trace(),
    ));
    session.register_control(control(
        "AGT.CMD.210.206.DSK",
        |s| s.memory_label(),
        |_| Ok(()),
    ));
    session.register_control(control(
        "AGT.CMD.220.201.DSK",
        |s| s.schedule_label(),
        |_| Ok(()),
    ));
    session.register_control(control(
        "AGT.CMD.220.202.DSK",
        |s| s.program_label(),
        |s| s.act_program(),
    ));
    session.register_control(control(
        "AGT.PRF.110.405.DSK",
        |s| s.credential_label(),
        |_| Ok(()),
    ));
}
