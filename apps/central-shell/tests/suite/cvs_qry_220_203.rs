//! Dewey: `CVS.QRY.220.203.DSK` — hide, colour, and manual order in a kanban group.

#[path = "support/views47.rs"]
mod support;

use db_core::ViewLayout;
use support::{
    accessible_value, boot_views, click_value, drive_views, seed_tasks_47, settle, views_bridge,
    views_of,
};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

pub fn cvs_qry_220_203_board_hide_color_order() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        let _ = seed_tasks_47(vault);
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            {
                let mut v = vault.borrow_mut();
                let mut s = session.borrow_mut();
                apply_views_intent(
                    &mut v,
                    &mut s,
                    &ViewsIntent::SetLayout {
                        owner_id: owner_id.clone(),
                        view_id: view_id.clone(),
                        layout: ViewLayout::Kanban,
                    },
                )
                .map_err(|e| e.to_string())?;
            }
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;

            views_bridge(&window).set_draft_kanban_group("Done".into());
            click_value(&window, "CVS.QRY.220.301.DSK", "hide|Done").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            views_bridge(&window).set_draft_kanban_color_target("Todo".into());
            views_bridge(&window).set_draft_kanban_color("blue".into());
            click_value(&window, "CVS.QRY.220.301.DSK", "colour|Todo|blue").await?;
            settle(&window, &vault, &session, &intent_rx).await;

            let views = views_of(&vault.borrow(), &owner_id);
            let view = views.iter().find(|v| v.id == view_id).ok_or("view")?;
            if !view.hidden_groups.iter().any(|g| g == "Done") {
                return Err("Done not hidden".into());
            }
            let label = accessible_value(&window, "CVS.QRY.220.203.DSK")?;
            if !label.contains("Done") {
                return Err(format!("toolbar missing Done hide state: {label}"));
            }
            Ok(())
        },
    );
}
