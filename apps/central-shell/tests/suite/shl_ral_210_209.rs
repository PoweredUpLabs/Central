//! Dewey: `SHL.RAL.210.209.DSK` — Space conversation entry on the Space sidebar.

#[path = "support/sprint19.rs"]
mod sprint19;

use slint::ComponentHandle;

use sprint19::{
    accessible_value, boot_vault, click_label, drive_shell, label_count, wait_until, SPACE,
};

pub fn shl_ral_210_209_space_conversation_entry() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_vault(|vault| {
        let conversation = vault
            .ensure_space_conversation(SPACE)
            .expect("conversation");
        assert_eq!(conversation.id, format!("conv-{SPACE}"));
        let again = vault
            .ensure_space_conversation(SPACE)
            .expect("same conversation");
        assert_eq!(again.id, conversation.id);
    });
    drive_shell(boot, |window| async move {
        let entry = format!("conv-{SPACE}|count:1");
        window
            .global::<central_shell::CentralUiBridge>()
            .set_settings_modal_open(true);
        slint::platform::update_timers_and_animations();
        if !wait_until(|| label_count(&window, "SHL.RAL.210.209.DSK") == 1).await {
            return Err("settings did not show the conversation row".into());
        }
        let value = accessible_value(&window, "SHL.RAL.210.209.DSK")?;
        if value != entry {
            return Err(format!("conversation entry was {value}"));
        }
        if label_count(&window, "CVS.BLK.260.201.DSK") != 0 {
            return Err("conversation layout was open before the sidebar entry".into());
        }
        click_label(&window, "SHL.RAL.210.209.DSK").await?;
        let opened = wait_until(|| label_count(&window, "CVS.BLK.260.201.DSK") == 1).await;
        if !opened {
            return Err("the settings row did not open the space conversation".into());
        }
        window
            .global::<central_shell::CentralUiBridge>()
            .set_settings_modal_open(true);
        slint::platform::update_timers_and_animations();
        let after = accessible_value(&window, "SHL.RAL.210.209.DSK")?;
        if after != entry {
            return Err(format!("opening created another conversation: {after}"));
        }
        Ok(())
    });
}
