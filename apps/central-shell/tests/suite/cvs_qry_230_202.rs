//! Dewey: `CVS.QRY.230.202.DSK` — drag over empty time to create a block.

#[path = "support/schedule48.rs"]
mod pointer;
#[path = "support/views47.rs"]
mod support;

use db_core::{PropertyValue, ViewLayout};
use pointer::{drag, find};
use support::{boot_views, drive_views, seed_tasks_47, settle};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

use crate::i_slint_backend_testing;

/// Dewey: `CVS.QRY.230.202.DSK`
pub fn cvs_qry_230_202_drag_creates_a_block() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        let _ = seed_tasks_47(vault);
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
            let count = || {
                session.borrow().schedule_unscheduled.len() + session.borrow().schedule_blocks.len()
            };

            // Due date carries no time yet, so nothing is made and the reason shows.
            let before = count();
            drag(&window, (x, at(9 * 60)), (x, at(10 * 60)));
            settle(&window, &vault, &session, &intent_rx).await;
            let notice = session.borrow().schedule_notice.clone();
            if !notice.contains("has no time") || count() != before {
                return Err(format!("not refused: {notice:?}"));
            }

            vault
                .borrow()
                .set_property_date_includes_time(&due_property.id, true)
                .map_err(|e| e.to_string())?;
            // The refusal took a line above the hours.
            let top = find(&window, "CVS.QRY.230.201.DSK", "2024-03-05")?
                .absolute_position()
                .y;
            let at = |minute: i32| top + (minute as f32) / 60.0 * 48.0;
            drag(&window, (x, at(9 * 60)), (x, at(10 * 60)));
            settle(&window, &vault, &session, &intent_rx).await;
            let blocks = session.borrow().schedule_blocks.clone();
            let block = blocks.first().ok_or("no block made")?;
            // Without an End property a block shows for half an hour.
            if (block.start, block.end) != (9 * 60, 9 * 60 + 30) {
                return Err(format!("made at {}..{}", block.start, block.end));
            }
            let due = vault
                .borrow()
                .get_object(&block.id)
                .ok()
                .flatten()
                .and_then(|d| db_core::doc_property(&d, "due_date").cloned());
            if due != Some(PropertyValue::DateTime(local(9, 0))) {
                return Err(format!("start saved as {due:?}"));
            }
            Ok(())
        },
    );
}
