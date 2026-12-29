//! Dewey: `CVS.QRY.230.302.DSK` — Schedule Previous, Today, Next and the now line.

#[path = "support/views47.rs"]
mod support;

use chrono::Local;
use db_core::ViewLayout;
use i_slint_backend_testing::ElementHandle;
use support::{boot_views, drive_views, seed_tasks_47, settle, views_bridge};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

use crate::i_slint_backend_testing;

/// Dewey: `CVS.QRY.230.302.DSK`
pub fn cvs_qry_230_302_step_days_and_now_line() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        let _ = seed_tasks_47(vault);
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            apply_views_intent(
                &mut vault.borrow_mut(),
                &mut session.borrow_mut(),
                &ViewsIntent::SetLayout {
                    owner_id: owner_id.clone(),
                    view_id: view_id.clone(),
                    layout: ViewLayout::Schedule,
                },
            )
            .map_err(|e| e.to_string())?;
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;
            let press = |value: &str| {
                ElementHandle::find_by_accessible_label(&window, "CVS.QRY.230.302.DSK")
                    .find(|e| e.accessible_value().as_deref() == Some(value))
                    .map(|e| e.invoke_accessible_default_action())
                    .ok_or_else(|| format!("no {value} button"))
            };
            press("next")?;
            settle(&window, &vault, &session, &intent_rx).await;
            if session.borrow().schedule_now_minute.is_some() {
                return Err("no now line on another day".into());
            }
            press("today")?;
            settle(&window, &vault, &session, &intent_rx).await;
            if session.borrow().schedule_day != Local::now().format("%Y-%m-%d").to_string() {
                return Err("today did not return".into());
            }
            if views_bridge(&window).get_schedule_now_minute() < 0 {
                return Err("now line on today".into());
            }
            Ok(())
        },
    );
}
