//! Dewey: `CVS.SHR.210.101.DSK` — outbound shared objects table.

#[path = "support/sprint7.rs"]
mod sprint7;

use sprint7::{accessible_value, boot_vault, drive_shell, seed_ucan_shares, show_share_dashboard};

pub fn cvs_shr_210_101_outbound_shared_objects_table() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_vault(seed_ucan_shares);
    drive_shell(boot, show_share_dashboard, |window| async move {
        let value = accessible_value(&window, "CVS.SHR.210.101.DSK")?;
        if !value.contains("Outbound Brief") || !value.contains("UCAN") {
            return Err(format!("outbound table was {value}"));
        }
        if value.contains("Inbound Note") {
            return Err(format!("outbound table included inbound row: {value}"));
        }
        let lowered = value.to_lowercase();
        if lowered.contains("owner")
            || lowered.contains("editor")
            || lowered.contains("viewer")
            || lowered.contains("invite")
        {
            return Err(format!("outbound table used an ACL label: {value}"));
        }
        Ok(())
    });
}
