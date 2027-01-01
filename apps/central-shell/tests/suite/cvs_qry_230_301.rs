//! Dewey: `CVS.QRY.230.301.DSK` — drag to move and resize blocks and to place rows on the hours.

#[path = "support/schedule48.rs"]
mod pointer;
#[path = "support/views47.rs"]
mod support;

use db_core::{PropertyValue, ViewLayout};
use pointer::{drag, find};
use support::{boot_views, drive_views, seed_tasks_47, settle};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

use crate::i_slint_backend_testing;

/// Dewey: `CVS.QRY.230.301.DSK`
pub fn cvs_qry_230_301_drag_moves_resizes_and_places() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        let _ = seed_tasks_47(vault);
        let _ = vault.create_object(
            "space-personal-vault",
            db_core::ObjectType::Task,
            "Loose",
            None,
        );
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            let due_property = vault
                .borrow()
                .property_object_by_key("space-personal-vault", "due_date")
                .map_err(|e| e.to_string())?
                .ok_or("a Due date property")?;
            session.borrow_mut().schedule_day = "2024-03-05".into();
            let show = ViewsIntent::SetLayout {
                owner_id: owner_id.clone(),
                view_id: view_id.clone(),
                layout: ViewLayout::Schedule,
            };
            apply_views_intent(&mut vault.borrow_mut(), &mut session.borrow_mut(), &show)
                .map_err(|e| e.to_string())?;
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;
            // One hour is 48px; the hours open at 08:00 on a day that is not today.
            let hours = find(&window, "CVS.QRY.230.201.DSK", "2024-03-05")?;
            let empty = find(&window, "CVS.QRY.230.202.DSK", "")?;
            let x = empty.absolute_position().x + 20.0;
            let top = hours.absolute_position().y;
            let at = |minute: i32| top + (minute as f32) / 60.0 * 48.0;
            let local = |h: u32, m: u32| {
                chrono::NaiveDate::from_ymd_opt(2024, 3, 5)
                    .and_then(|d| d.and_hms_opt(h, m, 0))
                    .and_then(|d| d.and_local_timezone(chrono::Local).earliest())
                    .map(|d| db_core::timed_value_ms(d.timestamp_millis()))
                    .unwrap_or(0)
            };
            let ends = vault
                .borrow()
                .create_property_object(
                    "space-personal-vault",
                    "ends_at",
                    "Ends at",
                    db_core::PropertyFormat::Date,
                )
                .map_err(|e| e.to_string())?;
            for id in [&due_property.id, &ends.id] {
                vault
                    .borrow()
                    .set_property_date_includes_time(id, true)
                    .map_err(|e| e.to_string())?;
            }
            let bind = ViewsIntent::SetDateBinding {
                owner_id: owner_id.clone(),
                view_id: view_id.clone(),
                start: None,
                end: Some("ends_at".into()),
            };
            apply_views_intent(&mut vault.borrow_mut(), &mut session.borrow_mut(), &bind)
                .map_err(|e| e.to_string())?;
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;
            let span = |id: &str| {
                session
                    .borrow()
                    .schedule_blocks
                    .iter()
                    .find(|b| b.id == id)
                    .map(|b| (b.start, b.end))
            };

            // A tray row dragged onto 09:00 gets a half hour there.
            let id = session
                .borrow()
                .schedule_unscheduled
                .first()
                .ok_or("an unscheduled task")?
                .id
                .clone();
            let row = find(&window, "CVS.QRY.230.102.DSK", &format!("unscheduled|{id}"))?;
            let from = row.absolute_position();
            drag(&window, (from.x + 10.0, from.y + 8.0), (x, at(9 * 60)));
            settle(&window, &vault, &session, &intent_rx).await;
            if span(&id) != Some((9 * 60, 9 * 60 + 30)) {
                return Err(format!("placed at {:?}", span(&id)));
            }

            // Dragging the block down 45 minutes moves both ends.
            let block = find(&window, "CVS.QRY.230.201.DSK", &format!("{id}|"))?;
            let y = block.absolute_position().y + 8.0;
            drag(&window, (x, y), (x, y + 36.0));
            settle(&window, &vault, &session, &intent_rx).await;
            if span(&id) != Some((9 * 60 + 45, 10 * 60 + 15)) {
                return Err(format!("moved to {:?}", span(&id)));
            }

            // Dragging its bottom edge changes only the end.
            let edge = find(&window, "CVS.QRY.230.301.DSK", &format!("resize|{id}"))?;
            let y = edge.absolute_position().y + 3.0;
            drag(&window, (x, y), (x, y + 48.0));
            settle(&window, &vault, &session, &intent_rx).await;
            if span(&id) != Some((9 * 60 + 45, 11 * 60 + 15)) {
                return Err(format!("resized to {:?}", span(&id)));
            }
            Ok(())
        },
    );
}
