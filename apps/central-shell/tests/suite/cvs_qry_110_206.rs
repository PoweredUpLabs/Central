//! Dewey: `CVS.QRY.110.206.DSK` — search inside the view.

#[path = "support/views43.rs"]
mod support;

use support::{accessible_value, boot_views, click_label, drive_views, seed_tasks, settle};

pub fn cvs_qry_110_206_search_inside_view_matches_titles_and_body() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        seed_tasks(vault, 30);
    });
    drive_views(
        boot,
        |window, vault, _owner_id, _view_id, session, intent_rx| async move {
            click_label(&window, "CVS.QRY.110.206.DSK").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            let value = accessible_value(&window, "CVS.QRY.110.206.DSK")?;
            if value != "Task" {
                return Err(format!("search text expected Task, got {value:?}"));
            }
            if support::row_count(&window) == 0 {
                return Err("search hid every row".into());
            }
            Ok(())
        },
    );
}
