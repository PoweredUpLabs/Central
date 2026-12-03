//! Dewey: `CVS.QRY.010.202.DSK` — new row uses view default type/template + filter fill.

#[path = "support/views43.rs"]
mod support;

use db_core::{Condition, FilterTree, FilterValue, ObjectType, ViewDef, ViewLayout};
use support::{boot_views, click_value, drive_views, settle, OWNER_ID, SPACE, VIEW_ID};

pub fn cvs_qry_010_202_row_uses_view_default_type_and_template() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        let owner = vault
            .create_object_with_id(OWNER_ID, SPACE, ObjectType::Task, "Tasks", None)
            .expect("owner");
        let mut view = ViewDef::new(VIEW_ID, "High only", ViewLayout::Grid);
        view.default_type_id = Some("task".into());
        view.filter = FilterTree::Rule {
            property_key: "priority".into(),
            condition: Condition::Equal,
            value: FilterValue::Text("High".into()),
        };
        vault.save_view(&owner.id, &view).expect("view");
    });
    drive_views(
        boot,
        |window, vault, _owner_id, _view_id, session, intent_rx| async move {
            click_value(&window, "CVS.QRY.010.202.DSK", "new-row").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            let tasks = vault
                .borrow()
                .query_objects(
                    SPACE,
                    Some(&ObjectType::Task),
                    &[],
                    Some(&db_core::QueryCapability::owner()),
                )
                .map_err(|e| e.to_string())?;
            let created = tasks
                .iter()
                .find(|t| t.title() == "Untitled")
                .ok_or("missing Untitled row")?;
            match created.public_properties.get("priority") {
                Some(db_core::PropertyValue::Text(v) | db_core::PropertyValue::Select(v))
                    if v == "High" => {}
                other => return Err(format!("filter default not applied: {other:?}")),
            }
            Ok(())
        },
    );
}
