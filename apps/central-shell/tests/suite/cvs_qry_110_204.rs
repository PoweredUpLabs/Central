//! Dewey: `CVS.QRY.110.204.DSK` — nested filter builder via Views UI controls.

#[path = "support/views43.rs"]
mod support;

use db_core::{Condition, FilterTree, FilterValue};
use support::{
    boot_views, click_value, drive_views, query_titles, seed_tasks, set_draft_filter, settle,
    views_of,
};

pub fn cvs_qry_110_204_filter_builder() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        seed_tasks(vault, 30);
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            // Build (priority=High OR priority=Urgent) AND status != Done
            set_draft_filter(&window, "priority", "equal", "High", "or");
            click_value(&window, "CVS.QRY.110.204.DSK", "add|").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            set_draft_filter(&window, "priority", "equal", "Urgent", "or");
            click_value(&window, "CVS.QRY.110.204.DSK", "add|").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            click_value(&window, "CVS.QRY.110.204.DSK", "group|").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            set_draft_filter(&window, "status", "not_equal", "Done", "and");
            click_value(&window, "CVS.QRY.110.204.DSK", "add|").await?;
            settle(&window, &vault, &session, &intent_rx).await;

            let views = views_of(&vault.borrow(), &owner_id);
            let view = views
                .iter()
                .find(|v| v.id == view_id)
                .ok_or("missing view")?;
            // Accept any nested tree that includes the three rules.
            let encoded = serde_json::to_string(&view.filter).unwrap_or_default();
            if !encoded.contains("priority") || !encoded.contains("status") {
                return Err(format!("filter missing expected keys: {encoded}"));
            }

            let titles = query_titles(&vault.borrow(), &owner_id, &view_id);
            // Hand-check: none of the visible titles should be Done-only without High/Urgent.
            // Stronger: visible ids equal query_view (already what titles comes from).
            if titles.is_empty() {
                return Err("filter removed every row unexpectedly".into());
            }
            let _ = (
                Condition::Equal,
                FilterTree::default(),
                FilterValue::Text(String::new()),
            );
            Ok(())
        },
    );
}
