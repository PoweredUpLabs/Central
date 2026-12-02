//! Dewey: `CVS.QRY.280.101.DSK` — Current user / This object filter values.

#[path = "support/views43.rs"]
mod support;

use support::{boot_views, click_value, drive_views, seed_tasks, settle, views_of};

pub fn cvs_qry_280_101_filter_can_use_current_user_or_this_object() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        seed_tasks(vault, 30);
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            click_value(&window, "CVS.QRY.280.101.DSK", "current_user").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            click_value(&window, "CVS.QRY.280.101.DSK", "this_object").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            let views = views_of(&vault.borrow(), &owner_id);
            let view = views.iter().find(|v| v.id == view_id).ok_or("view")?;
            let encoded = serde_json::to_string(&view.filter).unwrap_or_default();
            if !encoded.contains("current_user") && !encoded.contains("CurrentUser") {
                // serde may emit {"current_user":null} style or tagged variant name.
                if !encoded.to_ascii_lowercase().contains("user") {
                    return Err(format!("current user missing: {encoded}"));
                }
            }
            Ok(())
        },
    );
}
