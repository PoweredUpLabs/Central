//! Dewey: `CVS.QRY.260.201.DSK` — calendar by date property.

#[path = "support/views47.rs"]
mod support;

use support::{accessible_value, boot_views, drive_views, seed_tasks_47, settle, views_of};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

pub fn cvs_qry_260_201_calendar_grouped_by_one_date_property() {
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
                s.calendar_month = "2024-01".into();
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
            }
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;
            let view = views_of(&vault.borrow(), &owner_id)
                .into_iter()
                .find(|v| v.id == view_id)
                .ok_or("view")?;
            if view.date_property.as_deref() != Some("due") {
                return Err(format!("date_property {:?}", view.date_property));
            }
            let label = accessible_value(&window, "CVS.QRY.260.201.DSK")?;
            if !label.contains("due") {
                return Err(format!("calendar label {label}"));
            }
            Ok(())
        },
    );
}
