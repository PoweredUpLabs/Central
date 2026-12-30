//! Dewey: `CVS.SCM.250.201.DSK` — optional type bundles install on request and a second device adopts them.

#[path = "support/sprint19.rs"]
mod sprint19;

use slint::ComponentHandle;
use sprint19::{accessible_value, boot_vault, click_label, drive_shell, wait_until};

const DEFINITION: &str = "meeting:agenda:text,when:date;decision:outcome:text";

pub fn cvs_scm_250_201_optional_type_bundle_install_and_adopt() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_vault(|_| {});
    drive_shell(boot, |window| async move {
        let initial = accessible_value(&window, "CVS.SCM.250.201.DSK")?;
        if initial != "available:bundle-meetings" {
            return Err(format!("bundle was not optional: {initial}"));
        }
        click_label(&window, "CVS.SCM.250.201.DSK").await?;
        let expected = format!("installed:bundle-meetings:{DEFINITION}|adopted:{DEFINITION}");
        let bridge = window.global::<central_shell::CentralUiBridge>();
        // The install also seeds a second vault (the owner's other device), which takes
        // well over one `wait_until` in a debug build.
        let mut installed = false;
        for _ in 0..8 {
            installed = wait_until(|| bridge.get_s19_bundle_value().as_str() == expected).await;
            if installed {
                break;
            }
        }
        if !installed {
            return Err(format!(
                "bundle value was {}",
                bridge.get_s19_bundle_value()
            ));
        }
        let value = accessible_value(&window, "CVS.SCM.250.201.DSK")?;
        if value != expected {
            return Err(format!("installed bundle was {value}"));
        }
        if !bridge.get_s19_bundle_installed() {
            return Err("bundle stayed optional after the user installed it".into());
        }
        Ok(())
    });
}
