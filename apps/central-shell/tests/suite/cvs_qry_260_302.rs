//! Dewey: `CVS.QRY.260.302.DSK` — Calendar Month or Week switch with Previous, Today, Next.

#[path = "support/views47.rs"]
mod support;

use db_core::CalendarSpan;
use i_slint_backend_testing::ElementHandle;
use support::{boot_views, drive_views, seed_tasks_47, settle, views_of};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

use crate::i_slint_backend_testing;

/// Dewey: `CVS.QRY.260.302.DSK`
pub fn cvs_qry_260_302_switch_and_step_by_week() {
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
                &ViewsIntent::SetCalendarProperty {
                    owner_id: owner_id.clone(),
                    view_id: view_id.clone(),
                    date_property: "due".into(),
                },
            )
            .map_err(|e| e.to_string())?;
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;
            let press = |value: &str| {
                ElementHandle::find_by_accessible_label(&window, "CVS.QRY.260.302.DSK")
                    .find(|e| e.accessible_value().as_deref() == Some(value))
                    .map(|e| e.invoke_accessible_default_action())
                    .ok_or_else(|| format!("no {value} button"))
            };
            press("week")?;
            settle(&window, &vault, &session, &intent_rx).await;
            let span = views_of(&vault.borrow(), &owner_id)
                .into_iter()
                .find(|v| v.id == view_id)
                .ok_or("view")?
                .calendar_span;
            if span != CalendarSpan::Week {
                return Err(format!("saved span {span:?}"));
            }
            let today = session.borrow().calendar_anchor.clone();
            press("next")?;
            settle(&window, &vault, &session, &intent_rx).await;
            if session.borrow().calendar_anchor <= today {
                return Err("next did not move on a week".into());
            }
            press("today")?;
            settle(&window, &vault, &session, &intent_rx).await;
            if session.borrow().calendar_anchor != today {
                return Err("today did not return".into());
            }
            press("month")?;
            settle(&window, &vault, &session, &intent_rx).await;
            if session.borrow().calendar_span != "month" {
                return Err("month did not return".into());
            }
            Ok(())
        },
    );
}
