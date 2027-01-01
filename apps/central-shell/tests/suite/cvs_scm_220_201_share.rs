//! Dewey: `CVS.SCM.220.201.DSK` — template share marketplace actions show honest coming-soon notices.

#[path = "support/sprint7.rs"]
mod sprint7;

use central_shell::UiObjectCard;
use slint::{ComponentHandle, SharedString};
use sprint7::{accessible_value, click_label, drive_shell, wait_until};

fn template_object_card() -> UiObjectCard {
    UiObjectCard {
        id: "tmpl-test".into(),
        space_id: "space-personal-vault".into(),
        title: "Weekly review".into(),
        type_key: "system/template".into(),
        type_name: "Template".into(),
        status: SharedString::new(),
        priority: SharedString::new(),
        updated_at_label: SharedString::new(),
        summary_props: SharedString::new(),
        is_private: false,
        start_minute_24h: 0,
        duration_minutes: 0,
        thumbnail_cid: SharedString::new(),
        thumbnail_bytes: 0,
        is_done: false,
    }
}

pub fn cvs_scm_220_201_share_coming_soon_notices() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = sprint7::boot_vault(|_| {});
    drive_shell(
        boot,
        |window| {
            let bridge = window.global::<central_shell::CentralUiBridge>();
            bridge.set_active_view_mode("object_editor".into());
            bridge.set_active_object(template_object_card());
            bridge.set_template_editing_target_display("Note".into());
            bridge.set_template_share_open(true);
            bridge.set_template_marketplace_published(true);
            bridge.set_central_network_joined(true);
        },
        |window| async move {
            let notice_key = "CVS.SCM.220.201.DSK@template-flow-notice:*";
            let button_code = "CVS.SCM.220.201.DSK";
            let cases = [
                ("marketplace-update", "coming soon"),
                ("marketplace-unpublish", "coming soon"),
            ];
            for (value, needle) in cases {
                click_label(&window, &format!("{button_code}@!{value}#button")).await?;
                let ok = wait_until(|| {
                    accessible_value(&window, notice_key)
                        .is_ok_and(|v| v.to_lowercase().contains(needle))
                })
                .await;
                if !ok {
                    return Err(format!("expected notice after {value}"));
                }
                let bridge = window.global::<central_shell::CentralUiBridge>();
                bridge.set_template_flow_notice_open(false);
            }

            bridge_actions_publish_and_join(&window).await?;
            Ok(())
        },
    );
}

async fn bridge_actions_publish_and_join(
    window: &central_shell::CentralShell,
) -> Result<(), String> {
    let bridge = window.global::<central_shell::CentralUiBridge>();
    bridge.invoke_template_publish_submit();
    let notice_key = "CVS.SCM.220.201.DSK@template-flow-notice:*";
    if !wait_until(|| {
        accessible_value(window, notice_key).is_ok_and(|v| v.to_lowercase().contains("coming soon"))
    })
    .await
    {
        return Err("expected notice after publish submit".to_string());
    }
    if bridge.get_template_marketplace_published() {
        return Err("publish submit must not flip marketplace published".to_string());
    }

    bridge.set_template_flow_notice_open(false);
    bridge.set_template_join_network_open(true);
    bridge.set_central_network_terms_accepted(true);
    bridge.set_central_network_username_draft("powerline".into());
    bridge.set_central_network_username_status("available".into());
    bridge.invoke_central_network_join_submit();
    if !wait_until(|| {
        accessible_value(window, notice_key).is_ok_and(|v| v.to_lowercase().contains("coming soon"))
    })
    .await
    {
        return Err("expected notice after join submit".to_string());
    }
    Ok(())
}
