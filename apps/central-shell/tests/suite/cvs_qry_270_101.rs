//! Dewey: `CVS.QRY.270.101.DSK` — graph of links between objects.

#[path = "support/views47.rs"]
mod support;

use db_core::ViewLayout;
use support::{
    accessible_value, boot_views, click_value, drive_views, seed_tasks_47, settle, views_bridge,
};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

pub fn cvs_qry_270_101_graph_of_links_including_space_home() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(|vault| {
        let _ = seed_tasks_47(vault);
    });
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            let ids: Vec<String> = session
                .borrow()
                .row_ids_csv
                .split(',')
                .map(str::to_string)
                .filter(|s| !s.is_empty())
                .collect();
            let (a, b) = (
                ids.first().cloned().unwrap_or_default(),
                ids.get(1).cloned().unwrap_or_default(),
            );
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

            if !a.is_empty() && !b.is_empty() {
                views_bridge(&window).set_draft_link_source(a.clone().into());
                views_bridge(&window).set_draft_link_target(b.clone().into());
                click_value(&window, "CVS.QRY.270.101.DSK", &format!("link|{a}|{b}")).await?;
                settle(&window, &vault, &session, &intent_rx).await;
                let links = vault.borrow().links_of(&a).map_err(|e| e.to_string())?;
                if !links.iter().any(|id| id == &b) {
                    return Err(format!("expected link {a}->{b}, got {links:?}"));
                }
            }
            let label = accessible_value(&window, "CVS.QRY.270.101.DSK")?;
            if label.is_empty() || label == "[]" {
                return Err("graph empty".into());
            }
            Ok(())
        },
    );
}
