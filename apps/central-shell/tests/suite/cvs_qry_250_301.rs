//! Dewey: `CVS.QRY.250.301.DSK` — list compact/regular style switch.

#[path = "support/views47.rs"]
mod support;

use db_core::ViewLayout;
use support::{
    accessible_value, boot_views, click_value, drive_views, seed_tasks_47, settle, views_of,
};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

pub fn cvs_qry_250_301_list_styles_switch() {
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
                        layout: ViewLayout::List,
                    },
                )
                .map_err(|e| e.to_string())?;
            }
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;

            click_value(&window, "CVS.QRY.250.301.DSK", "regular").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            if session.borrow().list_style != "regular" {
                return Err(format!(
                    "expected regular, got {}",
                    session.borrow().list_style
                ));
            }
            let label = accessible_value(&window, "CVS.QRY.250.103.DSK")?;
            if label != "regular" {
                return Err(format!("list style control {label}"));
            }

            click_value(&window, "CVS.QRY.250.301.DSK", "compact").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            if session.borrow().list_style != "compact" {
                return Err(format!(
                    "expected compact, got {}",
                    session.borrow().list_style
                ));
            }
            let _ = views_of(&vault.borrow(), &owner_id);
            Ok(())
        },
    );
}
