//! Dewey: `CVS.QRY.260.201.DSK` — calendar by date property.

#[path = "support/views47.rs"]
mod support;

use slint::Model;
use support::{accessible_value, boot_views, drive_views, seed_tasks_47, settle, views_of};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

pub fn cvs_qry_260_201_calendar_grouped_by_one_date_property() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        let _ = seed_tasks_47(vault);
        // More than one page of rows on a single day.
        let due = db_core::PropertyValue::DateTime(db_core::utc_day_millis(2024, 1, 20));
        for i in 0..120 {
            let doc = vault
                .create_object(
                    "space-personal-vault",
                    db_core::ObjectType::Task,
                    &format!("Busy {i}"),
                    None,
                )
                .expect("task");
            vault
                .set_typed_property(&doc.id, "due_date", due.clone(), true)
                .expect("due");
        }
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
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
            let view = views_of(&vault.borrow(), &owner_id)
                .into_iter()
                .find(|v| v.id == view_id)
                .ok_or("view")?;
            if view.date_property.as_deref() != Some("due") {
                return Err(format!("date_property {:?}", view.date_property));
            }
            let label = accessible_value(&window, "CVS.QRY.260.201.DSK")?;
            if !label.contains("due") {
                return Err(format!("calendar label {label}"));
            }
            let day = support::views_bridge(&window)
                .get_calendar_days()
                .iter()
                .find(|cell| cell.day == "2024-01-20")
                .ok_or("20 January")?;
            if day.count < 120 {
                return Err(format!("only {} of 120 on the day", day.count));
            }
            Ok(())
        },
    );
}
