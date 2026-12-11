//! Dewey: `CVS.SCM.210.201.DSK` — custom ObjectType creation.

#[path = "support/sprint7.rs"]
mod sprint7;

use slint::ComponentHandle;
use sprint7::{accessible_value, boot_vault, click_label, drive_shell, open_schema, wait_until};

pub fn cvs_scm_210_201_custom_object_type_creation() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_vault(|_| {});
    drive_shell(
        boot,
        |window| {
            open_schema(window);
            let bridge = window.global::<central_shell::CentralUiBridge>();
            bridge.set_new_type_name("Vendor".into());
            bridge.set_new_type_props_csv("Region, Notes".into());
        },
        |window| async move {
            click_label(&window, "CVS.SCM.210.201.DSK@!new#button").await?;
            let bridge = window.global::<central_shell::CentralUiBridge>();
            let ready = wait_until(|| bridge.get_selected_type_key().as_str() == "vendor").await;
            if !ready {
                return Err(format!(
                    "selected type stayed {}",
                    bridge.get_selected_type_key()
                ));
            }
            let summary = bridge.get_schema_property_summary().to_string();
            if !summary.contains("region:text") || !summary.contains("notes:text") {
                return Err(format!("schema summary was {summary}"));
            }
            let value = accessible_value(&window, "CVS.SCM.210.201.DSK@!new#button")?;
            if value != "vendor" {
                return Err(format!("create-type accessible value was {value}"));
            }
            Ok(())
        },
    );
}
