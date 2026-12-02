//! Dewey: `CVS.SCM.220.202.DSK` — apply a system/template to a new object.

#[path = "support/sprint7.rs"]
mod sprint7;

use slint::{ComponentHandle, Model};
use sprint7::{
    accessible_value, boot_vault, click_label, drive_shell, open_schema, push_intents, wait_until,
};
use ui_bridge::UiIntent;

pub fn cvs_scm_220_202_apply_template_to_new_object() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let mut boot = boot_vault(|_| {});
    push_intents(
        &mut boot,
        vec![UiIntent::SaveTemplate {
            name: "Standup".to_string(),
            target_type_key: "task".to_string(),
            block_lines: "/h1 Agenda | /todo Bring notes".to_string(),
        }],
    );
    let template_id = boot.snapshot.selected_template_id.clone();
    assert!(!template_id.is_empty(), "template id missing before apply");
    drive_shell(
        boot,
        |window| open_schema(window),
        |window| async move {
            let value = accessible_value(&window, "CVS.SCM.220.202.DSK")?;
            if value != template_id {
                return Err(format!("apply accessible value was {value}"));
            }
            click_label(&window, "CVS.SCM.220.202.DSK").await?;
            let bridge = window.global::<central_shell::CentralUiBridge>();
            let ready = wait_until(|| {
                let title = bridge.get_active_object().title.to_string();
                if title != "Standup" {
                    return false;
                }
                let blocks = bridge.get_active_object_blocks();
                let has_agenda = (0..blocks.row_count()).any(|index| {
                    blocks.row_data(index).is_some_and(|block| {
                        block.block_type.as_str() == "h1" && block.text.as_str() == "Agenda"
                    })
                });
                let has_todo = (0..blocks.row_count()).any(|index| {
                    blocks.row_data(index).is_some_and(|block| {
                        block.block_type.as_str() == "todo" && block.text.as_str() == "Bring notes"
                    })
                });
                has_agenda && has_todo
            })
            .await;
            if !ready {
                return Err(format!(
                    "applied object stayed {}",
                    bridge.get_active_object().title
                ));
            }
            Ok(())
        },
    );
}
