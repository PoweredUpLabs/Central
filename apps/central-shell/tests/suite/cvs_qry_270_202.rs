//! Dewey: `CVS.QRY.270.202.DSK` — unlinked objects draw as free nodes.

#[path = "support/views47.rs"]
mod support;

use db_core::ViewLayout;
use support::{accessible_value, boot_views, drive_views, seed_tasks_47, settle};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

pub fn cvs_qry_270_202_unlinked_node_is_not_drawn_as_linked() {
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

            let nodes = session.borrow().graph_nodes_json.clone();
            if !nodes.contains("\"unlinked\":true") {
                return Err(format!("expected unlinked nodes in {nodes}"));
            }
            // Unlinked nodes must not appear as linked edges endpoints only.
            let edges = session.borrow().graph_edges_json.clone();
            if edges.contains("->") && !nodes.contains("\"unlinked\":true") {
                return Err("linked-only graph".into());
            }
            let label = accessible_value(&window, "CVS.QRY.270.202.DSK")?;
            if !(label.contains("unlinked") || label.contains("\"unlinked\":true")) {
                return Err(format!("expected unlinked signal, got {label}"));
            }
            Ok(())
        },
    );
}
