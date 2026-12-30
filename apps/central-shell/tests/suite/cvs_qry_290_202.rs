//! Dewey: `CVS.QRY.290.202.DSK` — give an undated Timeline row dates.

#[path = "support/views47.rs"]
mod support;

use db_core::{PropertyValue, ViewLayout};
use i_slint_backend_testing::ElementHandle;
use support::{boot_views, drive_views, seed_tasks_47, settle};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

use crate::i_slint_backend_testing;

/// Dewey: `CVS.QRY.290.202.DSK`
pub fn cvs_qry_290_202_date_an_undated_row() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        let _ = seed_tasks_47(vault);
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            let id = session
                .borrow()
                .row_ids_csv
                .split(',')
                .next()
                .ok_or("a task")?
                .to_string();
            vault
                .borrow_mut()
                .set_typed_property(&id, "due_date", PropertyValue::Text(String::new()), true)
                .map_err(|e| e.to_string())?;
            session.borrow_mut().timeline_from = "2024-03-01".into();
            apply_views_intent(
                &mut vault.borrow_mut(),
                &mut session.borrow_mut(),
                &ViewsIntent::SetLayout {
                    owner_id: owner_id.clone(),
                    view_id: view_id.clone(),
                    layout: ViewLayout::Timeline,
                },
            )
            .map_err(|e| e.to_string())?;
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;
            let spot = format!("date|{id}");
            if !ElementHandle::find_by_accessible_label(&window, "CVS.QRY.290.202.DSK")
                .any(|e| e.accessible_value().as_deref() == Some(spot.as_str()))
            {
                return Err("no spot to date the row".into());
            }
            support::views_bridge(&window).invoke_date_span(id.as_str().into(), 4);
            settle(&window, &vault, &session, &intent_rx).await;
            let due = vault
                .borrow()
                .get_object(&id)
                .ok()
                .flatten()
                .and_then(|d| db_core::doc_property(&d, "due_date").cloned());
            // The day may carry the store's noon offset for date-only values.
            let day = db_core::utc_day_millis(2024, 3, 5);
            match due {
                Some(PropertyValue::DateTime(ms)) if (ms - day).abs() < 86_400_000 => {}
                other => return Err(format!("dated to {other:?}")),
            }
            if session.borrow().timeline_undated.iter().any(|r| r.id == id) {
                return Err("the row is still undated".into());
            }
            Ok(())
        },
    );
}
