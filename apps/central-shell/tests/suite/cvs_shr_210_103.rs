//! Dewey: `CVS.SHR.210.103.DSK` — group ShareGrants by Space with generic labels.

#[path = "support/sprint7.rs"]
mod sprint7;

use sprint7::{accessible_value, boot_vault, drive_shell, seed_ucan_shares, show_share_dashboard};

pub fn cvs_shr_210_103_group_grants_by_space() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_vault(seed_ucan_shares);
    drive_shell(boot, show_share_dashboard, |window| async move {
        let value = accessible_value(&window, "CVS.SHR.210.103.DSK")?;
        if !value.contains("Space · Studio") || !value.contains("Space · Field") {
            return Err(format!("space groups were {value}"));
        }
        if !value.contains("Outbound Brief") || !value.contains("Inbound Note") {
            return Err(format!("grouped titles were {value}"));
        }
        let lowered = value.to_lowercase();
        if lowered.contains("owner")
            || lowered.contains("editor")
            || lowered.contains("viewer")
            || lowered.contains("invite")
        {
            return Err(format!("group labels used an ACL role: {value}"));
        }
        Ok(())
    });
}
