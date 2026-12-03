//! Dewey: `CVS.QRY.240.101.DSK` — gallery grid of cards.

#[path = "support/views47.rs"]
mod support;

use db_core::ViewLayout;
use support::{accessible_value, boot_views, drive_views, seed_tasks_47, settle};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

pub fn cvs_qry_240_101_gallery_grid() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        let _ = seed_tasks_47(vault);
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            {
                let mut v = vault.borrow_mut();
                let mut s = session.borrow_mut();
                apply_views_intent(
                    &mut v,
                    &mut s,
                    &ViewsIntent::SetLayout {
                        owner_id: owner_id.clone(),
                        view_id: view_id.clone(),
                        layout: ViewLayout::Gallery,
                    },
                )
                .map_err(|e| e.to_string())?;
            }
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;
            let label = accessible_value(&window, "CVS.QRY.240.101.DSK")?;
            if !label.contains('|') {
                return Err(format!("gallery grid label {label}"));
            }
            if session.borrow().total == 0 {
                return Err("gallery empty".into());
            }
            Ok(())
        },
    );
}
