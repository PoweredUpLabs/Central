//! Dewey: `CVS.QRY.220.202.DSK` — move a kanban card between columns.

#[path = "support/views47.rs"]
mod support;

use db_core::{PropertyValue, ViewLayout};
use support::{
    boot_views, click_value, drive_views, first_task_id, seed_tasks_47, settle, views_bridge,
};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

pub fn cvs_qry_220_202_kanban_move_status() {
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
            views_bridge(&window).set_draft_move_group("Done".into());
            click_value(
                &window,
                "CVS.QRY.220.202.DSK",
                &format!("move|{object_id}|Done"),
            )
            .await?;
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
                return Err(format!(
                    "status not Done: {:?}",
                    doc.public_properties.get("status")
                ));
            }
            if doc.public_properties.get("done") != Some(&PropertyValue::Boolean(true)) {
                return Err(format!(
                    "moving to Done must tick Done, got {:?}",
                    doc.public_properties.get("done")
                ));
            }
            Ok(())
        },
    );
}
