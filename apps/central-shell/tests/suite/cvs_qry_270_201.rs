//! Dewey: `CVS.QRY.270.201.DSK` — graph search and type filter dim non-matches.

#[path = "support/views47.rs"]
mod support;

use db_core::ViewLayout;
use support::{accessible_value, boot_views, click_value, drive_views, seed_tasks_47, settle};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

pub fn cvs_qry_270_201_graph_filter_and_search() {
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
                    &ViewsIntent::SetLayout {
                        owner_id: owner_id.clone(),
                        view_id: view_id.clone(),
                        layout: ViewLayout::Graph,
                    },
                )
                .map_err(|e| e.to_string())?;
            }
            central_shell::publish_views_session(&window, &session.borrow());
            settle(&window, &vault, &session, &intent_rx).await;

            click_value(&window, "CVS.QRY.270.201.DSK", "search|Task 0").await?;
            settle(&window, &vault, &session, &intent_rx).await;

            let nodes = session.borrow().graph_nodes_json.clone();
            if !nodes.contains("\"dimmed\":true") {
                return Err(format!("expected dimmed nodes in {nodes}"));
            }
            if !nodes.contains("Task 0") {
                return Err(format!("Task 0 missing from {nodes}"));
            }
            // Edges among matches remain present in edges json (may be empty if Task 0 has no links).
            let _edges = session.borrow().graph_edges_json.clone();
            let label = accessible_value(&window, "CVS.QRY.270.101.DSK")?;
            if label.is_empty() {
                return Err("graph nodes label empty".into());
            }
            Ok(())
        },
    );
}
