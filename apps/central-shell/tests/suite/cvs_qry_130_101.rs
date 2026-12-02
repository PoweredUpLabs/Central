//! Dewey: `CVS.QRY.130.101.DSK` — filter chips and clear-all.

#[path = "support/views43.rs"]
mod support;

use support::{
    accessible_value, boot_views, click_value, drive_views, seed_tasks, set_draft_filter, settle,
    views_of,
};

pub fn cvs_qry_130_101_filter_chips_and_clear() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        seed_tasks(vault, 30);
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            set_draft_filter(&window, "status", "not_equal", "Done", "and");
            click_value(&window, "CVS.QRY.110.204.DSK", "add|").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            let chips = accessible_value(&window, "CVS.QRY.130.101.DSK")?;
            if chips == "none" || chips.is_empty() {
                return Err(format!("expected filter chips, got {chips:?}"));
            }
            click_value(&window, "CVS.QRY.130.101.DSK", "clear").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            let cleared = accessible_value(&window, "CVS.QRY.130.101.DSK")?;
            if cleared != "none" && !cleared.is_empty() {
                // After clear, chips label should be empty/"none".
                let views = views_of(&vault.borrow(), &owner_id);
                let view = views.iter().find(|v| v.id == view_id).ok_or("view")?;
                match &view.filter {
                    db_core::FilterTree::All { children } if children.is_empty() => {}
                    other => return Err(format!("filter not cleared: {other:?} / ui={cleared}")),
                }
            }
            Ok(())
        },
    );
}
