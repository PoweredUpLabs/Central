//! Dewey: `CVS.QRY.250.204.DSK` — edit what a query watches (filter source).

#[path = "support/views43.rs"]
mod support;

use support::{
    boot_views, click_value, drive_views, seed_tasks, set_draft_filter, settle, views_of,
};

pub fn cvs_qry_250_204_edit_query_watch() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        seed_tasks(vault, 30);
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            set_draft_filter(&window, "status", "equal", "Todo", "and");
            click_value(&window, "CVS.QRY.110.204.DSK", "add|").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            let views = views_of(&vault.borrow(), &owner_id);
            let view = views.iter().find(|v| v.id == view_id).ok_or("view")?;
            let encoded = serde_json::to_string(&view.filter).unwrap_or_default();
            if !encoded.contains("Todo") && !encoded.contains("status") {
                return Err(format!("watch filter not updated: {encoded}"));
            }
            Ok(())
        },
    );
}
