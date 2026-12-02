//! Dewey: `CVS.QRY.910.001.DSK` — empty state creates a row.

#[path = "support/views43.rs"]
mod support;

use db_core::{Condition, FilterTree, FilterValue, ObjectType, ViewDef, ViewLayout};
use support::{
    boot_views, click_value, drive_views, query_titles, settle, OWNER_ID, SPACE, VIEW_ID,
};

pub fn cvs_qry_910_001_empty_state_creates_a_row() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        let owner = vault
            .create_object_with_id(OWNER_ID, SPACE, ObjectType::Task, "Tasks", None)
            .expect("owner");
        let mut view = ViewDef::new(VIEW_ID, "Impossible", ViewLayout::Grid);
        // Filter no task can satisfy → empty grid.
        view.filter = FilterTree::Rule {
            property_key: "title".into(),
            condition: Condition::Equal,
            value: FilterValue::Text("__no_such_task__".into()),
        };
        view.default_type_id = Some("task".into());
        vault.save_view(&owner.id, &view).expect("view");
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            let empty = support::accessible_value(&window, "CVS.QRY.910.001.DSK")?;
            if empty != "empty" && empty != "create" {
                // Either the empty banner or the create button.
                return Err(format!("expected empty state, got {empty}"));
            }
            click_value(&window, "CVS.QRY.910.001.DSK", "create").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            // Creating fills filter defaults so the row stays visible; if filter is title=
            // __no_such_task__, create still adds an object — count objects in space.
            let tasks = vault
                .borrow()
                .query_objects(
                    SPACE,
                    Some(&ObjectType::Task),
                    &[],
                    Some(&db_core::QueryCapability::owner()),
                )
                .map_err(|e| e.to_string())?;
            // Owner is also Task-typed; expect at least owner + created.
            if tasks.len() < 2 {
                return Err(format!(
                    "expected created row; tasks={} titles={:?}",
                    tasks.len(),
                    query_titles(&vault.borrow(), &owner_id, &view_id)
                ));
            }
            Ok(())
        },
    );
}
