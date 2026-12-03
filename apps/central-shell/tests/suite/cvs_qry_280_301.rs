//! Dewey: `CVS.QRY.280.301.DSK` — drop onto filtered view writes filter properties.
//! The old Graph view's "Drop onto view" strip is gone (Anytype has none), so this
//! drives the drop through the views bridge, as a drag onto the view will.

#[path = "support/views47.rs"]
mod support;

use db_core::{
    Condition, FilterTree, FilterValue, ObjectType, PropertyValue, QueryCapability, ViewContext,
    ViewLayout,
};
use support::{
    boot_views, drive_views, seed_tasks_47, settle, views_bridge, SPACE, VIEW_ID,
};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

pub fn cvs_qry_280_301_drop_onto_filtered_view() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        let owner = seed_tasks_47(vault);
        // Filter view to High priority only.
        let mut views = vault.views_of(&owner).expect("views");
        let view = views.iter_mut().find(|v| v.id == VIEW_ID).expect("view");
        view.filter = FilterTree::All {
            children: vec![FilterTree::Rule {
                property_key: "priority".into(),
                condition: Condition::Equal,
                value: FilterValue::Select("High".into()),
            }],
        };
        let saved = view.clone();
        vault.save_view(&owner, &saved).expect("save filter");
        // Create a task that fails the filter.
        let low = vault
            .create_object(SPACE, ObjectType::Task, "Low orphan", Some("Todo"))
            .expect("low");
        vault
            .set_typed_property(
                &low.id,
                "priority",
                PropertyValue::Select("Low".into()),
                true,
            )
            .expect("priority");
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            {
                let mut v = vault.borrow_mut();
                let mut s = session.borrow_mut();
                apply_views_intent(
                    &mut v,
                    &mut s,
                    &ViewsIntent::OpenView {
                        owner_id: owner_id.clone(),
                        view_id: view_id.clone(),
                    },
                )
                .map_err(|e| e.to_string())?;
                apply_views_intent(
                    &mut v,
                    &mut s,
                    &ViewsIntent::SetLayout {
                        owner_id: owner_id.clone(),
                        view_id: view_id.clone(),
                        layout: ViewLayout::Grid,
                    },
                )
                .map_err(|e| e.to_string())?;
            }
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;

            let orphan = vault
                .borrow()
                .query_objects(
                    SPACE,
                    Some(&ObjectType::Task),
                    &[],
                    Some(&QueryCapability::owner()),
                )
                .map_err(|e| e.to_string())?
                .into_iter()
                .find(|d| d.title() == "Low orphan")
                .ok_or("missing orphan")?
                .id;
            views_bridge(&window).set_draft_drop_object_id(orphan.clone().into());
            views_bridge(&window).invoke_drop_onto_view(orphan.clone().into());
            settle(&window, &vault, &session, &intent_rx).await;

            let stored = vault
                .borrow()
                .get_object(&orphan)
                .map_err(|e| e.to_string())?
                .ok_or("missing after drop")?;
            if stored
                .public_properties
                .get("priority")
                .and_then(PropertyValue::as_text)
                != Some("High")
            {
                return Err(format!(
                    "priority not rewritten: {:?}",
                    stored.public_properties
                ));
            }
            let ctx = ViewContext::now(0);
            let result = vault
                .borrow()
                .query_view(
                    &owner_id,
                    &view_id,
                    &ctx,
                    0,
                    100,
                    Some(&QueryCapability::owner()),
                )
                .map_err(|e| e.to_string())?;
            if !result.rows.iter().any(|r| r.id == orphan) {
                return Err("dropped object not visible in query_view".into());
            }
            Ok(())
        },
    );
}
