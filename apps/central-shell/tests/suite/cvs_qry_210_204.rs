//! Dewey: `CVS.QRY.210.204.DSK` — set one property on selected rows via grid controls.

#[path = "support/views43.rs"]
mod support;

use db_core::{ObjectType, PropertyValue, QueryCapability};
use support::{boot_views, click_value, drive_views, seed_tasks, set_draft_batch, settle, SPACE};

pub fn cvs_qry_210_204_set_property_on_selected_rows() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        seed_tasks(vault, 30);
    });
    drive_views(
        boot,
        |window, vault, _owner_id, _view_id, session, intent_rx| async move {
            let ids = support::selected_row_ids(&window, 3);
            if ids.len() < 3 {
                return Err(format!("need 3 rows, got {}", ids.len()));
            }
            support::set_selected_ids_csv(&window, &ids.join(","));
            support::invoke_select_rows(&window, &ids.join(","));
            settle(&window, &vault, &session, &intent_rx).await;
            set_draft_batch(&window, "status", "Done", "set");
            click_value(&window, "CVS.QRY.210.204.DSK", "status=Done").await?;
            settle(&window, &vault, &session, &intent_rx).await;

            let mut changed = 0usize;
            for id in &ids {
                let doc = vault
                    .borrow()
                    .get_object(id)
                    .map_err(|e| e.to_string())?
                    .ok_or_else(|| format!("missing {id}"))?;
                if doc.public_properties.get("status")
                    == Some(&PropertyValue::Select("Done".into()))
                {
                    changed += 1;
                }
            }
            if changed != 3 {
                return Err(format!("expected 3 changed, got {changed}"));
            }
            let _ = (ObjectType::Task, QueryCapability::owner(), SPACE);
            Ok(())
        },
    );
}
