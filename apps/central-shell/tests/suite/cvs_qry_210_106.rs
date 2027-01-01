//! Dewey: `CVS.QRY.210.106.DSK` — extra column summaries.

#[path = "support/views43.rs"]
mod support;

use db_core::{QueryCapability, ViewContext};
use support::{
    accessible_value, boot_views, click_value, drive_views, seed_tasks, settle, VIEW_ID,
};

pub fn cvs_qry_210_106_extra_summaries() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        seed_tasks(vault, 30);
    });
    drive_views(
        boot,
        |window, vault, owner_id, _view_id, session, intent_rx| async move {
            for kind in [
                "count_unique",
                "percent_empty",
                "percent_not_empty",
                "range",
            ] {
                click_value(&window, "CVS.TBL.410.101.DSK", "column:score").await?;
                click_value(&window, "CVS.QRY.210.106.DSK", kind).await?;
                settle(&window, &vault, &session, &intent_rx).await;
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis() as i64)
                    .unwrap_or(0);
                let ctx = ViewContext::now(now);
                let result = vault
                    .borrow()
                    .query_view(
                        &owner_id,
                        VIEW_ID,
                        &ctx,
                        0,
                        100,
                        Some(&QueryCapability::owner()),
                    )
                    .map_err(|e| e.to_string())?;
                let summary = result
                    .summaries
                    .iter()
                    .find(|(k, _)| k == "score")
                    .map(|(_, v)| v.clone())
                    .ok_or_else(|| format!("missing summary for {kind}"))?;
                let ui = accessible_value(&window, "CVS.QRY.210.105.DSK")?;
                if !ui.contains(&summary) && !summary.is_empty() {
                    // Footer should reflect hand-computed vault summary.
                    return Err(format!(
                        "footer {ui:?} missing summary {summary:?} for {kind}"
                    ));
                }
            }
            Ok(())
        },
    );
}
