//! Dewey: `CVS.SCM.220.201.DSK` — template share, marketplace flag, coming-soon notices.

#[path = "support/sprint7.rs"]
mod sprint7;

use central_shell::UiObjectCard;
use slint::{ComponentHandle, SharedString};
use sprint7::{accessible_value, click_label, dewey_select, drive_shell, find_label, wait_until};

fn template_object_card() -> UiObjectCard {
    UiObjectCard {
        id: "tmpl-test".into(),
        space_id: "space-personal-vault".into(),
        title: "Weekly review".into(),
        type_key: "note".into(),
        type_name: "Note".into(),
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

fn prime_template_share_window(window: &central_shell::CentralShell) {
    let bridge = window.global::<central_shell::CentralUiBridge>();
    bridge.set_active_view_mode("object_editor".into());
    bridge.set_active_object(template_object_card());
    bridge.set_active_object_is_type_template(true);
    bridge.set_template_editing_target_display("Note".into());
    bridge.set_template_share_open(true);
}

pub fn cvs_scm_220_201_share_marketplace_hidden_when_disabled() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = sprint7::boot_vault(|_| {});
    drive_shell(
        boot,
        |window| {
            prime_template_share_window(window);
            let bridge = window.global::<central_shell::CentralUiBridge>();
            bridge.set_marketplace_enabled(false);
            // Published, so the hidden Update / Unpublish checks mean something.
            bridge.set_template_marketplace_published(true);
        },
        |window| async move {
            let code = "CVS.SCM.220.201.DSK";
            let hidden_publish =
                dewey_select(&window, &format!("{code}@publish-marketplace#button"));
            if !hidden_publish.is_empty() {
                return Err(
                    "Publish to marketplace should be hidden when marketplace_enabled is false"
                        .to_string(),
                );
            }
            let published_row = dewey_select(&window, &format!("{code}@marketplace-update#button"));
            if !published_row.is_empty() {
                return Err(
                    "marketplace Update should be hidden when marketplace_enabled is false"
                        .to_string(),
                );
            }
            let unpublish_row =
                dewey_select(&window, &format!("{code}@marketplace-unpublish#button"));
            if !unpublish_row.is_empty() {
                return Err(
                    "marketplace Unpublish should be hidden when marketplace_enabled is false"
                        .to_string(),
                );
            }
            click_label(&window, &format!("{code}@join-central-network#button")).await?;
            let bridge = window.global::<central_shell::CentralUiBridge>();
            if !bridge.get_template_join_network_open() {
                return Err("Join Central Network entry should open the join dialog".to_string());
            }
            // Sharing popover also opens while the rail keeps the editing type sidebar.
            bridge.set_template_join_network_open(false);
            bridge.set_right_sidebar_mode("edit-type".into());
            bridge.set_template_share_open(true);
            wait_until(|| find_label(&window, &format!("{code}@open-sharing#button")).is_ok())
                .await;
            click_label(&window, &format!("{code}@open-sharing#button")).await?;
            if !wait_until(|| find_label(&window, "SHL.RAL.440.401.DSK@open#groupbox").is_ok())
                .await
            {
                return Err("Open sharing and permissions should show the popover".to_string());
            }
            Ok(())
        },
    );
}

pub fn cvs_scm_220_201_share_coming_soon_notices() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = sprint7::boot_vault(|_| {});
    drive_shell(
        boot,
        |window| {
            prime_template_share_window(window);
            let bridge = window.global::<central_shell::CentralUiBridge>();
            bridge.set_marketplace_enabled(false);
        },
        |window| async move {
            let notice_key = "CVS.SCM.220.201.DSK@template-flow-notice:*";
            let code = "CVS.SCM.220.201.DSK";
            click_label(&window, &format!("{code}@join-central-network#button")).await?;
            let bridge = window.global::<central_shell::CentralUiBridge>();
            bridge.set_central_network_terms_accepted(true);
            bridge.set_central_network_username_draft("powerline".into());
            bridge.set_central_network_username_status("available".into());
            bridge.invoke_central_network_join_submit();
            if !wait_until(|| {
                accessible_value(&window, notice_key)
                    .is_ok_and(|v| v.to_lowercase().contains("coming soon"))
            })
            .await
            {
                return Err("expected notice after join submit".to_string());
            }
            Ok(())
        },
    );
}

pub fn cvs_scm_220_201_share_marketplace_notices_when_enabled() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = sprint7::boot_vault(|_| {});
    drive_shell(
        boot,
        |window| {
            prime_template_share_window(window);
            let bridge = window.global::<central_shell::CentralUiBridge>();
            bridge.set_marketplace_enabled(true);
            bridge.set_template_marketplace_published(true);
            bridge.set_central_network_joined(true);
        },
        |window| async move {
            let notice_key = "CVS.SCM.220.201.DSK@template-flow-notice:*";
            let button_code = "CVS.SCM.220.201.DSK";
            for value in ["marketplace-update", "marketplace-unpublish"] {
                click_label(&window, &format!("{button_code}@{value}#button")).await?;
                if !wait_until(|| {
                    accessible_value(&window, notice_key)
                        .is_ok_and(|v| v.to_lowercase().contains("coming soon"))
                })
                .await
                {
                    return Err(format!("expected notice after {value}"));
                }
                window
                    .global::<central_shell::CentralUiBridge>()
                    .set_template_flow_notice_open(false);
            }
            let bridge = window.global::<central_shell::CentralUiBridge>();
            bridge.invoke_template_publish_submit();
            if !wait_until(|| {
                accessible_value(&window, notice_key)
                    .is_ok_and(|v| v.to_lowercase().contains("coming soon"))
            })
            .await
            {
                return Err("expected notice after publish submit".to_string());
            }
            Ok(())
        },
    );
}
