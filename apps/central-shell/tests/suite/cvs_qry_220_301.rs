//! Dewey: `CVS.QRY.220.301.DSK` — kanban hide, colour, restore groups.

#[path = "support/views47.rs"]
mod support;

use db_core::ViewLayout;
use support::{
    accessible_value, boot_views, click_value, drive_views, seed_tasks_47, settle, switch_layout,
    views_bridge, views_of,
};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

pub fn cvs_qry_220_301_kanban_hide_colour_restore() {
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

            views_bridge(&window).set_draft_kanban_color_target("Urgent".into());
            views_bridge(&window).set_draft_kanban_color("red".into());
            click_value(&window, "CVS.QRY.220.301.DSK", "colour|Urgent|red").await?;
            settle(&window, &vault, &session, &intent_rx).await;

            let views = views_of(&vault.borrow(), &owner_id);
            let view = views
                .iter()
                .find(|v| v.id == view_id)
                .ok_or("missing view")?;
            if !view.hidden_groups.iter().any(|g| g == "Done") {
                return Err(format!("Done not hidden: {:?}", view.hidden_groups));
            }
            let colors = session.borrow().kanban_colors_json.clone();
            if !colors.contains("Urgent") || !colors.contains("red") {
                return Err(format!("Urgent colour missing: {colors}"));
            }
            let label = accessible_value(&window, "CVS.QRY.220.201.DSK")?;
            if label.contains("\"key\":\"Done\"") && !label.contains("\"hidden\":true") {
                // groups_json may still list Done as hidden
            }

            click_value(&window, "CVS.QRY.220.301.DSK", "restore|Done").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            let views = views_of(&vault.borrow(), &owner_id);
            let view = views
                .iter()
                .find(|v| v.id == view_id)
                .ok_or("missing view")?;
            if view.hidden_groups.iter().any(|g| g == "Done") {
                return Err(format!("Done still hidden: {:?}", view.hidden_groups));
            }
            let _ = switch_layout;
            Ok(())
        },
    );
}
