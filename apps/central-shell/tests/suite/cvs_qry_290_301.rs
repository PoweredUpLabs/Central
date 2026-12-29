//! Dewey: `CVS.QRY.290.301.DSK` — Timeline bars move and resize by whole days.

#[path = "support/views47.rs"]
mod support;

use db_core::{PropertyValue, ViewLayout};
use support::{boot_views, drive_views, seed_tasks_47, settle};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

use crate::i_slint_backend_testing;

/// Dewey: `CVS.QRY.290.301.DSK`
pub fn cvs_qry_290_301_move_and_resize_by_days() {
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
            let day = |d| db_core::utc_day_millis(2024, 3, d);
            vault
                .borrow_mut()
                .set_typed_property(&id, "due_date", PropertyValue::DateTime(day(3)), true)
                .map_err(|e| e.to_string())?;
            session.borrow_mut().timeline_from = "2024-03-01".into();
            for intent in [
                ViewsIntent::SetLayout {
                    owner_id: owner_id.clone(),
                    view_id: view_id.clone(),
                    layout: ViewLayout::Timeline,
                },
                ViewsIntent::SetTimelineGroup {
                    owner_id: owner_id.clone(),
                    view_id: view_id.clone(),
                    group_by: "status".into(),
                },
            ] {
                apply_views_intent(&mut vault.borrow_mut(), &mut session.borrow_mut(), &intent)
                    .map_err(|e| e.to_string())?;
            }
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;
            if session
                .borrow()
                .timeline_rows
                .iter()
                .any(|r| r.lane.is_empty())
            {
                return Err("every row has a lane".into());
            }
            let due = |vault: &db_core::VaultManager| {
                vault
                    .get_object(&id)
                    .ok()
                    .flatten()
                    .and_then(|d| db_core::doc_property(&d, "due_date").cloned())
            };
            support::views_bridge(&window).invoke_move_span(id.as_str().into(), 2, 2);
            settle(&window, &vault, &session, &intent_rx).await;
            let moved = due(&vault.borrow());
            if moved != Some(PropertyValue::DateTime(day(5) + 12 * 3_600_000)) {
                return Err(format!("moved to {moved:?}"));
            }
            // With no End property, resizing changes nothing.
            support::views_bridge(&window).invoke_move_span(id.as_str().into(), 0, 3);
            settle(&window, &vault, &session, &intent_rx).await;
            let same = due(&vault.borrow());
            if same != moved {
                return Err(format!("resize moved the start: {same:?}"));
            }
            // With an End property the left end moves the start, and stops at the end.
            apply_views_intent(
                &mut vault.borrow_mut(),
                &mut session.borrow_mut(),
                &ViewsIntent::SetDateBinding {
                    owner_id: owner_id.clone(),
                    view_id: view_id.clone(),
                    start: None,
                    end: Some("created_date".into()),
                },
            )
            .map_err(|e| e.to_string())?;
            vault
                .borrow_mut()
                .set_typed_property(&id, "created_date", PropertyValue::DateTime(day(8)), true)
                .map_err(|e| e.to_string())?;
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;
            support::views_bridge(&window).invoke_move_span(id.as_str().into(), 9, 0);
            settle(&window, &vault, &session, &intent_rx).await;
            let pulled = due(&vault.borrow());
            match pulled {
                Some(PropertyValue::DateTime(ms)) if ms >= day(8) && ms < day(9) => {}
                other => return Err(format!("the start passed the end: {other:?}")),
            }
            Ok(())
        },
    );
}
