//! Dewey: `CVS.QRY.210.205.DSK` — batch add/remove one multi-value.

#[path = "support/views43.rs"]
mod support;

use db_core::PropertyValue;
use support::{boot_views, click_value, drive_views, seed_tasks, set_draft_batch, settle};

pub fn cvs_qry_210_205_batch_edit_adds_or_removes_one_value() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        seed_tasks(vault, 30);
        let tasks = vault
            .query_objects(
                support::SPACE,
                Some(&db_core::ObjectType::Task),
                &[],
                Some(&db_core::QueryCapability::owner()),
            )
            .expect("tasks");
        for doc in tasks.iter().take(3) {
            vault
                .set_typed_property(
                    &doc.id,
                    "tags",
                    PropertyValue::MultiSelect(vec!["alpha".into()]),
                    true,
                )
                .expect("tags");
        }
    });
    drive_views(
        boot,
        |window, vault, _owner_id, _view_id, session, intent_rx| async move {
            let ids = support::selected_row_ids(&window, 3);
            support::invoke_select_rows(&window, &ids.join(","));
            settle(&window, &vault, &session, &intent_rx).await;
            set_draft_batch(&window, "tags", "beta", "add");
            click_value(&window, "CVS.QRY.210.205.DSK", "add").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            for id in &ids {
                let doc = vault.borrow().get_object(id).ok().flatten().ok_or("doc")?;
                match doc.public_properties.get("tags") {
                    Some(PropertyValue::MultiSelect(items))
                        if items.iter().any(|t| t == "beta") => {}
                    other => return Err(format!("add failed on {id}: {other:?}")),
                }
            }
            set_draft_batch(&window, "tags", "beta", "remove");
            click_value(&window, "CVS.QRY.210.205.DSK", "remove").await?;
            settle(&window, &vault, &session, &intent_rx).await;
            for id in &ids {
                let doc = vault.borrow().get_object(id).ok().flatten().ok_or("doc")?;
                match doc.public_properties.get("tags") {
                    Some(PropertyValue::MultiSelect(items))
                        if !items.iter().any(|t| t == "beta") => {}
                    other => return Err(format!("remove failed on {id}: {other:?}")),
                }
            }
            Ok(())
        },
    );
}
