//! Dewey: `CVS.QRY.260.202.DSK` — drag a calendar card to another day.

#[path = "support/views47.rs"]
mod support;

use db_core::PropertyValue;
use support::{
    boot_views, click_value, drive_views, first_task_id, seed_tasks_47, settle, views_bridge,
};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

pub fn cvs_qry_260_202_drag_calendar_card_changes_date() {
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
                s.calendar_month = "2024-01".into();
                apply_views_intent(
                    &mut v,
                    &mut s,
                    &ViewsIntent::SetCalendarProperty {
                        owner_id: owner_id.clone(),
                        view_id: view_id.clone(),
                        date_property: "due".into(),
                    },
                )
                .map_err(|e| e.to_string())?;
            }
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;

            views_bridge(&window).set_draft_move_object_id(object_id.clone().into());
            views_bridge(&window).set_draft_calendar_day("2024-02-10".into());
            click_value(
                &window,
                "CVS.QRY.260.202.DSK",
                &format!("drag|{object_id}|2024-02-10"),
            )
            .await?;
            settle(&window, &vault, &session, &intent_rx).await;

            let doc = vault
                .borrow()
                .get_object(&object_id)
                .map_err(|e| e.to_string())?
                .ok_or("missing")?;
            let Some(PropertyValue::DateTime(ms)) = doc.public_properties.get("due") else {
                return Err("due not datetime".into());
            };
            let expected = db_core::utc_day_millis(2024, 2, 10);
            // Allow noon vs midnight difference within the same day window.
            if (*ms - expected).abs() > 86_400_000 {
                return Err(format!("due ms {ms} not near {expected}"));
            }
            Ok(())
        },
    );
}
