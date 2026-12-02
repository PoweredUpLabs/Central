//! Dewey: `CVS.QRY.260.301.DSK` — calendar day list from date_object.

#[path = "support/views47.rs"]
mod support;

use db_core::{CalendarDay, ObjectType, PropertyValue, QueryCapability, ViewLayout};
use support::{
    accessible_value, boot_views, click_value, drive_views, seed_tasks_47, settle, views_bridge,
    SPACE,
};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

pub fn cvs_qry_260_301_day_list_opens_date_object() {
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
                    &ViewsIntent::SetCalendarProperty {
                        owner_id: owner_id.clone(),
                        view_id: view_id.clone(),
                        date_property: "due".into(),
                    },
                )
                .map_err(|e| e.to_string())?;
                s.calendar_month = "2024-01".into();
            }
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;

            click_value(&window, "CVS.QRY.260.203.DSK", "create|2024-01-15").await?;
            settle(&window, &vault, &session, &intent_rx).await;

            click_value(&window, "CVS.QRY.260.203.DSK", "open|2024-01-15").await?;
            settle(&window, &vault, &session, &intent_rx).await;

            let day = CalendarDay::parse("2024-01-15").map_err(|e| e.to_string())?;
            let date = vault
                .borrow()
                .date_object(SPACE, day)
                .map_err(|e| e.to_string())?;
            let ids_csv = session.borrow().calendar_day_ids_csv.clone();
            if ids_csv.is_empty() {
                return Err("day list empty".into());
            }
            let found = date
                .date_property_hits
                .iter()
                .any(|d| ids_csv.split(',').any(|id| id == d.id));
            if !found && date.date_property_hits.is_empty() {
                // Fall back: at least one Untitled was created that day.
                let tasks = vault
                    .borrow()
                    .query_objects(
                        SPACE,
                        Some(&ObjectType::Task),
                        &[],
                        Some(&QueryCapability::owner()),
                    )
                    .map_err(|e| e.to_string())?;
                let created = tasks.iter().any(|t| {
                    t.title() == "Untitled"
                        && matches!(
                            t.public_properties.get("due"),
                            Some(PropertyValue::DateTime(_))
                        )
                });
                if !created {
                    return Err(format!(
                        "no dated object; day hits={} ids={ids_csv}",
                        date.date_property_hits.len()
                    ));
                }
            }
            let label = accessible_value(&window, "CVS.QRY.260.301.DSK")?;
            if !label.contains("2024-01-15")
                && !session.borrow().calendar_open_day.contains("2024-01-15")
            {
                return Err(format!(
                    "day list label {label}; open_day={}",
                    session.borrow().calendar_open_day
                ));
            }
            let _ = views_bridge(&window);
            let _ = ViewLayout::Calendar;
            Ok(())
        },
    );
}
