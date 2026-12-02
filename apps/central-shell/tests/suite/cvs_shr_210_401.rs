//! Dewey: `CVS.SHR.210.401.DSK` — one-click Revoke Share. No confirm step.

#[path = "support/sprint7.rs"]
mod sprint7;

use slint::{ComponentHandle, Model};
use sprint7::{
    accessible_value, boot_vault, click_label, drive_shell, seed_ucan_shares, show_share_dashboard,
    wait_until,
};

pub fn cvs_shr_210_401_one_click_revoke_share() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_vault(seed_ucan_shares);
    drive_shell(boot, show_share_dashboard, |window| async move {
        let target = accessible_value(&window, "CVS.SHR.210.401.DSK")?;
        if target.is_empty() || target == "none" {
            return Err(format!("revoke target was {target}"));
        }
        click_label(&window, "CVS.SHR.210.401.DSK").await?;
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let revoked_id = target.clone();
        let ready = wait_until(|| {
            let grants = bridge.get_share_grants();
            (0..grants.row_count()).any(|index| {
                grants.row_data(index).is_some_and(|row| {
                    row.grant_id.as_str() == revoked_id
                        && row.revoked
                        && !row.ucan_cid.is_empty()
                        && row.visibility_label.as_str() == "UCAN share"
                })
            })
        })
        .await;
        if !ready {
            return Err(format!("grant {target} was not revoked"));
        }
        let next = bridge.get_share_revoke_target().to_string();
        if next == target {
            return Err(format!("revoke target stayed on the revoked grant {next}"));
        }
        Ok(())
    });
}
