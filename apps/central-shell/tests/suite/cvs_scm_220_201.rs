//! Dewey: `CVS.SCM.220.201.DSK` — reusable system/template block-tree editor.

#[path = "support/sprint7.rs"]
mod sprint7;

use slint::{ComponentHandle, Model};
use sprint7::{accessible_value, boot_vault, click_label, drive_shell, open_schema, wait_until};

pub fn cvs_scm_220_201_template_block_tree_editor() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_vault(|_| {});
    drive_shell(
        boot,
        |window| {
            open_schema(window);
            let bridge = window.global::<central_shell::CentralUiBridge>();
            bridge.set_template_name("Standup".into());
            bridge.set_template_target_type("task".into());
            bridge.set_template_blocks("/h1 Agenda | /todo Bring notes".into());
        },
        |window| async move {
            let draft = accessible_value(&window, "CVS.SCM.220.201.DSK@!select:*#button")?;
            if draft != "/h1 Agenda | /todo Bring notes" {
                return Err(format!("template editor value was {draft}"));
            }
            click_label(&window, "CVS.SCM.220.201.DSK@!select:*#button").await?;
            let bridge = window.global::<central_shell::CentralUiBridge>();
            let ready = wait_until(|| {
                let templates = bridge.get_templates();
                (0..templates.row_count()).any(|index| {
                    templates.row_data(index).is_some_and(|card| {
                        card.name.as_str() == "Standup"
                            && card.target_type.as_str() == "task"
                            && card.block_preview.contains("/h1 Agenda")
                            && card.block_preview.contains("/todo Bring notes")
                    })
                })
            })
            .await;
            if !ready {
                return Err("template block tree was not saved".to_string());
            }
            if bridge.get_selected_template_id().is_empty() {
                return Err("saved template was not selected".to_string());
            }
            Ok(())
        },
    );
}
