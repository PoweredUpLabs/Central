//! Dewey: `CVS.QRY.250.203.DSK` — drag/drop onto a view column and reorder.

#[path = "support/views47.rs"]
mod support;

use db_core::{PropertyValue, ViewLayout};
use support::{
    boot_views, click_value, drive_views, first_task_id, seed_tasks_47, settle, views_bridge,
    views_of,
};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

pub fn cvs_qry_250_203_drag_into_collection_and_reorder() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        let _ = seed_tasks_47(vault);
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            let object_id = first_task_id(&vault.borrow());
            {
                let mut v = vault.borrow_mut();
                let mut s = session.borrow_mut();
                apply_views_intent(
                    &mut v,
                    &mut s,
                    &ViewsIntent::SetLayout {
                        owner_id: owner_id.clone(),
                        view_id: view_id.clone(),
                        layout: ViewLayout::Kanban,
                    },
                )
                .map_err(|e| e.to_string())?;
            }
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;

            views_bridge(&window).set_draft_move_object_id(object_id.clone().into());
            click_value(&window, "CVS.QRY.250.203.DSK", "drop|Done").await?;
            settle(&window, &vault, &session, &intent_rx).await;

            let doc = vault
                .borrow()
                .get_object(&object_id)
                .map_err(|e| e.to_string())?
                .ok_or("missing")?;
            if doc
                .public_properties
                .get("status")
                .and_then(PropertyValue::as_text)
                != Some("Done")
            {
                return Err("card not moved into Done".into());
            }
            let view = views_of(&vault.borrow(), &owner_id)
                .into_iter()
                .find(|v| v.id == view_id)
                .ok_or("view")?;
            if !view.manual_order.is_empty() && !view.manual_order.contains(&object_id) {
                return Err(format!(
                    "manual order missing card: {:?}",
                    view.manual_order
                ));
            }
            Ok(())
        },
    );
}
