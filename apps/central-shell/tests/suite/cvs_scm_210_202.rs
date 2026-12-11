//! Dewey: `CVS.SCM.210.202.DSK` — property schema designer / type inspector.

#[path = "support/sprint7.rs"]
mod sprint7;

use slint::ComponentHandle;
use sprint7::{accessible_value, boot_vault, click_label, drive_shell, open_schema, wait_until};

pub fn cvs_scm_210_202_property_schema_designer() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_vault(|_| {});
    drive_shell(
        boot,
        |window| {
            open_schema(window);
            let bridge = window.global::<central_shell::CentralUiBridge>();
            bridge.set_schema_property_name("Lane".into());
            bridge.set_schema_property_format("number".into());
        },
        |window| async move {
            click_label(
                &window,
                "CVS.SCM.210.202.DSK@!format-pick@!add-property@!picker:*#button",
            )
            .await?;
            let bridge = window.global::<central_shell::CentralUiBridge>();
            let ready = wait_until(|| {
                bridge
                    .get_schema_property_summary()
                    .to_string()
                    .contains("lane:number")
            })
            .await;
            if !ready {
                return Err(format!(
                    "schema summary stayed {}",
                    bridge.get_schema_property_summary()
                ));
            }
            let value = accessible_value(
                &window,
                "CVS.SCM.210.202.DSK@!format-pick@!add-property@!picker:*#button",
            )?;
            if !value.contains("lane:number") {
                return Err(format!("schema accessible value was {value}"));
            }
            Ok(())
        },
    );
}
