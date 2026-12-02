//! Dewey: `CVS.QRY.250.205.DSK` — view survives a missing property.

#[path = "support/views43.rs"]
mod support;

use db_core::{Condition, FilterTree, FilterValue};
use support::{accessible_value, boot_views, drive_views, seed_tasks, settle, views_of};

pub fn cvs_qry_250_205_view_stays_editable_when_property_gone() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        seed_tasks(vault, 30);
        let mut views = vault.views_of(support::OWNER_ID).expect("views");
        if let Some(view) = views.iter_mut().find(|v| v.id == support::VIEW_ID) {
            view.filter = FilterTree::Rule {
                property_key: "gone_prop".into(),
                condition: Condition::Equal,
                value: FilterValue::Text("x".into()),
            };
            let saved = view.clone();
            vault.save_view(support::OWNER_ID, &saved).expect("save");
        }
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            settle(&window, &vault, &session, &intent_rx).await;
            // UI still mounts filter chips / builder for the active view.
            let _ = accessible_value(&window, "CVS.QRY.130.101.DSK")?;
            let views = views_of(&vault.borrow(), &owner_id);
            let view = views.iter().find(|v| v.id == view_id).ok_or("view")?;
            let encoded = serde_json::to_string(&view.filter).unwrap_or_default();
            if !encoded.contains("gone_prop") {
                return Err(format!("missing-property filter dropped: {encoded}"));
            }
            Ok(())
        },
    );
}
