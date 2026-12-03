//! Dewey: `CVS.QRY.260.203.DSK` — create an object on a calendar day.

#[path = "support/views47.rs"]
mod support;

use db_core::{ObjectType, QueryCapability};
use support::{boot_views, click_value, drive_views, seed_tasks_47, settle, SPACE};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

pub fn cvs_qry_260_203_create_object_on_chosen_calendar_day() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        let _ = seed_tasks_47(vault);
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            let before = vault
                .borrow()
                .query_objects(
                    SPACE,
                    Some(&ObjectType::Task),
                    &[],
                    Some(&QueryCapability::owner()),
                )
                .map_err(|e| e.to_string())?
                .len();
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

            click_value(&window, "CVS.QRY.260.203.DSK", "create|2024-01-22").await?;
            settle(&window, &vault, &session, &intent_rx).await;

            let after = vault
                .borrow()
                .query_objects(
                    SPACE,
                    Some(&ObjectType::Task),
                    &[],
                    Some(&QueryCapability::owner()),
                )
                .map_err(|e| e.to_string())?
                .len();
            if after <= before {
                return Err(format!("expected create, before={before} after={after}"));
            }
            Ok(())
        },
    );
}
