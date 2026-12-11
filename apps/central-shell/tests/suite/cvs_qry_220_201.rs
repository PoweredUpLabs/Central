//! Dewey: `CVS.QRY.220.201.DSK` — kanban columns from group_by.

#[path = "support/views47.rs"]
mod support;

use db_core::ViewLayout;
use support::{accessible_value, boot_views, drive_views, seed_tasks_47, settle, views_of};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

pub fn cvs_qry_220_201_kanban_columns() {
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
                apply_views_intent(
                    &mut v,
                    &mut s,
                    &ViewsIntent::SetKanbanOpts {
                        owner_id: owner_id.clone(),
                        view_id: view_id.clone(),
                        group_by: "status".into(),
                        hide_groups: vec![],
                        group_colors: Default::default(),
                        cover: None,
                    },
                )
                .map_err(|e| e.to_string())?;
            }
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;
            let views = views_of(&vault.borrow(), &owner_id);
            let view = views.iter().find(|v| v.id == view_id).ok_or("view")?;
            if view.group_by.as_deref() != Some("status") {
                return Err(format!("group_by {:?}", view.group_by));
            }
            if !matches!(view.layout, ViewLayout::Kanban) {
                return Err("layout not kanban".into());
            }
            let label = accessible_value(&window, "CVS.QRY.220.201.DSK")?;
            for status in ["To do", "Done", "Backlog", "In progress", "Design"] {
                if !label.contains(status) {
                    return Err(format!("missing column {status} in {label}"));
                }
            }
            Ok(())
        },
    );
}
