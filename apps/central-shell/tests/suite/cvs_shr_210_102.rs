//! Dewey: `CVS.SHR.210.102.DSK` — inbound shared objects table.

#[path = "support/sprint7.rs"]
mod sprint7;

use sprint7::{accessible_value, boot_vault, drive_shell, seed_ucan_shares, show_share_dashboard};

pub fn cvs_shr_210_102_inbound_shared_objects_table() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_vault(seed_ucan_shares);
    drive_shell(boot, show_share_dashboard, |window| async move {
        let value = accessible_value(&window, "CVS.SHR.210.102.DSK")?;
        if !value.contains("Inbound Note") || !value.contains("UCAN") {
            return Err(format!("inbound table was {value}"));
        }
        if value.contains("Outbound Brief") {
            return Err(format!("inbound table included outbound row: {value}"));
        }
        Ok(())
    });
}
