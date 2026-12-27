//! Dewey: `CVS.QRY.230.102.DSK` — Schedule all-day strip and Unscheduled tray.

#[path = "support/views47.rs"]
mod support;

use chrono::{Local, TimeZone};
use db_core::{PropertyValue, ViewLayout};
use i_slint_backend_testing::ElementHandle;
use slint::Model;
use support::{accessible_value, boot_views, drive_views, seed_tasks_47, settle, views_bridge};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

use crate::i_slint_backend_testing;

/// Dewey: `CVS.QRY.230.102.DSK`
pub fn cvs_qry_230_102_day_splits_timed_all_day_and_unscheduled() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        let _ = seed_tasks_47(vault);
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            let at = |hour, minute| {
                Local
                    .with_ymd_and_hms(2024, 3, 5, hour, minute, 0)
                    .single()
                    .map(|t| PropertyValue::DateTime(t.timestamp_millis()))
                    .ok_or("local time")
            };
            {
                let mut v = vault.borrow_mut();
                let mut s = session.borrow_mut();
                let ids: Vec<String> = s.row_ids_csv.split(',').map(String::from).collect();
                // Two overlapping blocks, one all-day and one with no date.
                for (id, value) in [
                    (&ids[0], at(9, 0)?),
                    (&ids[1], at(9, 15)?),
                    (
                        &ids[2],
                        PropertyValue::DateTime(db_core::utc_day_millis(2024, 3, 5)),
                    ),
                ] {
                    v.set_typed_property(id, "due_date", value, true)
                        .map_err(|e| e.to_string())?;
                }
                v.set_typed_property(
                    &ids[3],
                    "due_date",
                    PropertyValue::Text(String::new()),
                    true,
                )
                .map_err(|e| e.to_string())?;
                s.schedule_day = "2024-03-05".into();
                apply_views_intent(
                    &mut v,
                    &mut s,
                    &ViewsIntent::SetLayout {
                        owner_id: owner_id.clone(),
                        view_id: view_id.clone(),
                        layout: ViewLayout::Schedule,
                    },
                )
                .map_err(|e| e.to_string())?;
            }
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;
            accessible_value(&window, "CVS.QRY.230.201.DSK")?;
            let bridge = views_bridge(&window);
            let blocks: Vec<_> = bridge.get_schedule_blocks().iter().collect();
            let places: Vec<_> = blocks
                .iter()
                .map(|b| (b.time.to_string(), b.column, b.columns))
                .collect();
            if places
                != [
                    ("09:00-09:30".to_string(), 0, 2),
                    ("09:15-09:45".to_string(), 1, 2),
                ]
            {
                return Err(format!("blocks {places:?}"));
            }
            if bridge.get_schedule_all_day().row_count() != 1 {
                return Err("one all-day row".into());
            }
            if bridge.get_schedule_unscheduled().row_count() == 0 {
                return Err("an unscheduled row".into());
            }
            let trays = ElementHandle::find_by_accessible_label(&window, "CVS.QRY.230.102.DSK")
                .filter_map(|e| e.accessible_value())
                .collect::<Vec<_>>();
            if !trays.iter().any(|v| v.starts_with("all-day|")) {
                return Err(format!("trays {trays:?}"));
            }
            Ok(())
        },
    );
}
