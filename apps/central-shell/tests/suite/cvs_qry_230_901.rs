//! Dewey: `CVS.QRY.230.901.DSK` — Schedule with nothing on the day.

#[path = "support/views47.rs"]
mod support;

use db_core::ViewLayout;
use i_slint_backend_testing::ElementHandle;
use support::{accessible_value, boot_views, drive_views, seed_tasks_47, settle};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

use crate::i_slint_backend_testing;

/// Dewey: `CVS.QRY.230.901.DSK`
pub fn cvs_qry_230_901_empty_day_says_so() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        let _ = seed_tasks_47(vault);
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            apply_views_intent(
                &mut vault.borrow_mut(),
                &mut session.borrow_mut(),
                &ViewsIntent::SetLayout {
                    owner_id: owner_id.clone(),
                    view_id: view_id.clone(),
                    layout: ViewLayout::Schedule,
                },
            )
            .map_err(|e| e.to_string())?;
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;
            let press = |value: &str| {
                ElementHandle::find_by_accessible_label(&window, "CVS.QRY.230.302.DSK")
                    .find(|e| e.accessible_value().as_deref() == Some(value))
                    .map(|e| e.invoke_accessible_default_action())
                    .ok_or_else(|| format!("no {value} button"))
            };
            press("previous")?;
            for _ in 0..3 {
                settle(&window, &vault, &session, &intent_rx).await;
            }
            let text = accessible_value(&window, "CVS.QRY.230.901.DSK")?;
            if text != "Nothing scheduled." {
                return Err(text);
            }
            Ok(())
        },
    );
}
