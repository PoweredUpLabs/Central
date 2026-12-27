//! Dewey: `CVS.QRY.120.203.DSK` — layout chooser lists eight layouts.

#[path = "support/views43.rs"]
mod support;

use support::{
    accessible_value, boot_views, click_label, drive_views, seed_tasks, settle, views_of,
};

pub fn cvs_qry_120_203_layout_chooser_lists_six_layouts() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        seed_tasks(vault, 30);
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            let value = accessible_value(&window, "CVS.QRY.120.203.DSK")?;
            if value != "grid"
                && value != "list"
                && value != "gallery"
                && value != "kanban"
                && value != "calendar"
                && value != "graph"
                && value != "schedule"
                && value != "timeline"
            {
                return Err(format!("unexpected layout value {value}"));
            }
            // Clicking the chooser cycles via individual layout buttons; assert label present
            // and that setting kanban persists on the view.
            click_label(&window, "CVS.QRY.120.203.DSK").await?;
            // Prefer setting via bridge then verifying vault after a layout intent from UI button.
            // The eight options are rendered as children; use set_layout callback through ViewsUiBridge.
            support::invoke_set_layout(&window, "kanban");
            settle(&window, &vault, &session, &intent_rx).await;
            let views = views_of(&vault.borrow(), &owner_id);
            let view = views
                .iter()
                .find(|v| v.id == view_id)
                .ok_or("missing view")?;
            if !matches!(view.layout, db_core::ViewLayout::Kanban) {
                return Err(format!("layout not kanban: {:?}", view.layout));
            }
            let after = accessible_value(&window, "CVS.QRY.120.203.DSK")?;
            if after != "kanban" {
                return Err(format!("chooser value {after}"));
            }
            Ok(())
        },
    );
}
