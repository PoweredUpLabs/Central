//! Dewey: `CVS.QRY.210.105.DSK` — column summaries footer.

#[path = "support/views43.rs"]
mod support;

use support::{accessible_value, boot_views, click_value, drive_views, seed_tasks, settle};

pub fn cvs_qry_210_105_column_summaries() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        seed_tasks(vault, 30);
    });
    drive_views(
        boot,
        |window, vault, _owner_id, _view_id, session, intent_rx| async move {
            click_value(&window, "CVS.TBL.410.101.DSK", "column:score").await?;
            // Count is already on for this column, so picking it again turns it off first.
            click_value(&window, "CVS.QRY.210.106.DSK", "count").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            click_value(&window, "CVS.TBL.410.101.DSK", "column:score").await?;
            click_value(&window, "CVS.QRY.210.106.DSK", "count").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            let footer = accessible_value(&window, "CVS.QRY.210.105.DSK")?;
            if footer.is_empty() || footer == "[]" {
                return Err(format!("empty summaries footer: {footer}"));
            }
            Ok(())
        },
    );
}
