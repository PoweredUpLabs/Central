//! Dewey: `CVS.QRY.210.203.DSK` — column show/hide/resize/wrap/date display.

#[path = "support/views43.rs"]
mod support;

use support::{
    accessible_value, boot_views, click_value, drive_views, seed_tasks, settle, views_of,
};

pub fn cvs_qry_210_203_table_columns() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        seed_tasks(vault, 30);
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            let before = accessible_value(&window, "CVS.QRY.210.203.DSK")?;
            if before.is_empty() {
                return Err("columns json empty".into());
            }
            click_value(&window, "CVS.QRY.210.203.DSK", "resize").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            let views = views_of(&vault.borrow(), &owner_id);
            let view = views.iter().find(|v| v.id == view_id).ok_or("view")?;
            if view.columns.is_empty() {
                return Err("columns cleared unexpectedly".into());
            }
            Ok(())
        },
    );
}
