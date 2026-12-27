//! Dewey: `CVS.QRY.260.204.DSK` — Calendar week grid.

#[path = "support/views47.rs"]
mod support;

use chrono::{Local, NaiveDate, TimeZone};
use db_core::{CalendarSpan, PropertyValue};
use slint::Model;
use support::{accessible_value, boot_views, drive_views, seed_tasks_47, settle, views_bridge};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

/// Dewey: `CVS.QRY.260.204.DSK`
pub fn cvs_qry_260_204_week_lists_seven_days_with_times() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        let _ = seed_tasks_47(vault);
        let draft = db_core::LibraryPropertyDraft {
            name: "Starts at".into(),
            format: db_core::PropertyFormat::Date,
            options: Vec::new(),
            date_includes_time: true,
            allowed_type_keys: Vec::new(),
            display_format: None,
            type_keys: vec!["task".into()],
        };
        vault
            .define_library_property("space-personal-vault", draft)
            .expect("timed property");
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            // Wednesday 10 January 2024, 09:15 local.
            let at = Local
                .with_ymd_and_hms(2024, 1, 10, 9, 15, 0)
                .single()
                .ok_or("local time")?
                .timestamp_millis();
            let id;
            {
                let mut v = vault.borrow_mut();
                let mut s = session.borrow_mut();
                s.calendar_month = "2024-01".into();
                let set = |v: &mut db_core::VaultManager, s: &mut _, intent| {
                    apply_views_intent(v, s, &intent).map_err(|e| e.to_string())
                };
                set(
                    &mut v,
                    &mut s,
                    ViewsIntent::SetCalendarProperty {
                        owner_id: owner_id.clone(),
                        view_id: view_id.clone(),
                        date_property: "starts_at".into(),
                    },
                )?;
                id = s
                    .row_ids_csv
                    .split(',')
                    .next()
                    .ok_or("a seeded task")?
                    .to_string();
                v.set_typed_property(&id, "starts_at", PropertyValue::DateTime(at), true)
                    .map_err(|e| e.to_string())?;
                set(
                    &mut v,
                    &mut s,
                    ViewsIntent::SetCalendarSpan {
                        owner_id: owner_id.clone(),
                        view_id: view_id.clone(),
                        span: CalendarSpan::Week,
                    },
                )?;
                s.calendar_anchor = "2024-01-10".into();
                s.calendar_month = "2024-01".into();
                set(&mut v, &mut s, ViewsIntent::CloseCalendarDay)?;
            }
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;
            accessible_value(&window, "CVS.QRY.260.204.DSK")?;
            let days: Vec<_> = views_bridge(&window).get_calendar_days().iter().collect();
            if days.len() != 7 || days[0].day != "2024-01-08" || days[6].day != "2024-01-14" {
                return Err(format!("week of {} days", days.len()));
            }
            let first = days[2].items.row_data(0).ok_or("an item on Wednesday")?;
            if !first.title.starts_with("09:15 ") {
                return Err(format!("title {}", first.title));
            }
            // Moving it to another day keeps the time.
            apply_views_intent(
                &mut vault.borrow_mut(),
                &mut session.borrow_mut(),
                &ViewsIntent::DragCalendarCard {
                    object_id: id.clone(),
                    new_day: db_core::CalendarDay::parse("2024-01-12")
                        .map_err(|e| e.to_string())?,
                },
            )
            .map_err(|e| e.to_string())?;
            let time = session.borrow().calendar_times.get(&id).cloned();
            let day = NaiveDate::from_ymd_opt(2024, 1, 12).ok_or("day")?;
            let moved = vault
                .borrow()
                .get_object(&id)
                .map_err(|e| e.to_string())?
                .ok_or("task")?;
            match db_core::doc_property(&moved, "starts_at") {
                Some(PropertyValue::DateTime(ms))
                    if Local
                        .timestamp_millis_opt(*ms)
                        .single()
                        .is_some_and(|t| t.date_naive() == day) => {}
                other => return Err(format!("moved to {other:?}")),
            }
            if time.as_deref() != Some("09:15") {
                return Err(format!("time after the move {time:?}"));
            }
            Ok(())
        },
    );
}
