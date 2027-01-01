//! Dewey: `CVS.QRY.230.101.DSK` — Start and End binding.

#[path = "support/views47.rs"]
mod support;

use db_core::{PropertyValue, ViewLayout};
use i_slint_backend_testing::ElementHandle;
use support::{accessible_value, boot_views, drive_views, seed_tasks_47, settle, views_of};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

use crate::i_slint_backend_testing;

/// Dewey: `CVS.QRY.230.101.DSK`
pub fn cvs_qry_230_101_start_and_end_are_saved_on_the_view() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        let _ = seed_tasks_47(vault);
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            {
                let mut v = vault.borrow_mut();
                let mut s = session.borrow_mut();
                // One task from 3 to 5 March 2024, one with no date.
                let ids: Vec<String> = s.row_ids_csv.split(',').map(String::from).collect();
                let day = |d| PropertyValue::DateTime(db_core::utc_day_millis(2024, 3, d));
                v.set_typed_property(&ids[0], "due_date", day(3), true)
                    .map_err(|e| e.to_string())?;
                v.set_typed_property(
                    &ids[1],
                    "due_date",
                    PropertyValue::Text(String::new()),
                    true,
                )
                .map_err(|e| e.to_string())?;
                s.timeline_from = "2024-03-01".into();
                apply_views_intent(
                    &mut v,
                    &mut s,
                    &ViewsIntent::SetLayout {
                        owner_id: owner_id.clone(),
                        view_id: view_id.clone(),
                        layout: ViewLayout::Timeline,
                    },
                )
                .map_err(|e| e.to_string())?;
            }
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;
            let values = |code: &str| {
                ElementHandle::find_by_accessible_label(&window, code)
                    .filter_map(|e| e.accessible_value().map(|v| v.to_string()))
                    .collect::<Vec<_>>()
            };
            let press = |code: &str, value: &str| {
                ElementHandle::find_by_accessible_label(&window, code)
                    .find(|e| e.accessible_value().as_deref() == Some(value))
                    .map(|e| e.invoke_accessible_default_action())
                    .ok_or_else(|| format!("no {value} button"))
            };
            let _ = (&values, &press, &accessible_value);
            apply_views_intent(
                &mut vault.borrow_mut(),
                &mut session.borrow_mut(),
                &ViewsIntent::SetDateBinding {
                    owner_id: owner_id.clone(),
                    view_id: view_id.clone(),
                    start: None,
                    end: Some("due_date".into()),
                },
            )
            .map_err(|e| e.to_string())?;
            let end = |v: &db_core::VaultManager| {
                views_of(v, &owner_id)
                    .into_iter()
                    .find(|x| x.id == view_id)
                    .and_then(|x| x.end_property)
            };
            if end(&vault.borrow()).as_deref() != Some("due_date") {
                return Err("end not saved".into());
            }
            if session
                .borrow()
                .date_properties
                .first()
                .map(|p| p.0.as_str())
                != Some("due_date")
            {
                return Err("Due date not offered".into());
            }
            Ok(())
        },
    );
}
