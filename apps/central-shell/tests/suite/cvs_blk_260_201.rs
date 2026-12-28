//! Dewey: `CVS.BLK.260.201.DSK` — conversation layout with messages, authors, and mark-as-read.

#[path = "support/sprint19.rs"]
mod sprint19;

use slint::ComponentHandle;
use sprint19::{accessible_value, boot_vault, click_label, drive_shell, wait_until, SPACE};

pub fn cvs_blk_260_201_conversation_messages_authors_mark_read() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_vault(|vault| {
        vault
            .post_conversation_message(SPACE, "Ada", "Hello")
            .expect("ada");
        vault
            .post_conversation_message(SPACE, "Ben", "Ping")
            .expect("ben");
    });
    drive_shell(boot, |window| async move {
        window
            .global::<central_shell::CentralUiBridge>()
            .set_settings_modal_open(true);
        slint::platform::update_timers_and_animations();
        click_label(&window, "SHL.RAL.210.209.DSK").await?;
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let shown = wait_until(|| {
            bridge.get_s19_messages_value().as_str() == "unread:2|Ada:Hello|Ben:Ping"
                && bridge.get_s19_conversation_open()
        })
        .await;
        if !shown {
            return Err(format!("layout was {}", bridge.get_s19_messages_value()));
        }
        let value = accessible_value(&window, "CVS.BLK.260.201.DSK")?;
        if value != "unread:2|Ada:Hello|Ben:Ping" {
            return Err(format!("conversation layout was {value}"));
        }
        if bridge.get_s19_unread() != 2 {
            return Err(format!("unread count was {}", bridge.get_s19_unread()));
        }
        click_label(&window, "CVS.BLK.260.201.DSK").await?;
        let read = wait_until(|| {
            bridge.get_s19_messages_value().as_str() == "unread:0|Ada:Hello|Ben:Ping"
        })
        .await;
        if !read {
            return Err(format!(
                "after mark-as-read layout was {}",
                bridge.get_s19_messages_value()
            ));
        }
        if accessible_value(&window, "CVS.BLK.260.201.DSK")? != "unread:0|Ada:Hello|Ben:Ping" {
            return Err("mark-as-read did not keep the authors".into());
        }
        Ok(())
    });
}
