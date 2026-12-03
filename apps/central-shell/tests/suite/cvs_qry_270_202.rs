//! Dewey: `CVS.QRY.270.202.DSK` — "Search the graph", the box at the top left of the
//! Graph card (Figma page 6, frame 55:10315). Typing dims every object whose title
//! doesn't match; the matches stay bright. Clearing it brings everything back.

#[path = "support/graph270.rs"]
mod support;

use support::{
    boot_views, description, drive_views, exactly, graph_node, graph_nodes, seed_graph, settle,
    show_graph,
};

pub fn cvs_qry_270_202_graph_search() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(seed_graph);
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            show_graph(&vault, &session, &window, &owner_id, &view_id)?;
            settle(&window, &vault, &session, &intent_rx).await;
            let canvas = exactly(&window, "CVS.QRY.270.101.DSK", "nodes:41|edges:3|selected:")?;

            // An empty box at the top left of the card.
            let search = exactly(&window, "CVS.QRY.270.202.DSK", "")?;
            let p = search.absolute_position();
            let c = canvas.absolute_position();
            if p.x > c.x + 60.0 || p.y > c.y + 30.0 {
                return Err(format!("search not top left: {p:?}"));
            }
            if (search.size().height - 30.0).abs() > 1.0 {
                return Err(format!("search height {}", search.size().height));
            }
            if i_slint_backend_testing::ElementHandle::find_by_accessible_label(
                &window,
                "Search the graph",
            )
            .next()
            .is_none()
            {
                return Err("placeholder missing".into());
            }

            // Typing dims the others and is kept with the view.
            search.set_accessible_value("Task 01");
            settle(&window, &vault, &session, &intent_rx).await;
            if session.borrow().graph_search != "Task 01" {
                return Err(format!(
                    "search not saved: {:?}",
                    session.borrow().graph_search
                ));
            }
            let dimmed = graph_nodes(&window)
                .iter()
                .filter(|h| description(h).contains("dimmed|"))
                .count();
            if dimmed != 40 {
                return Err(format!("{dimmed} dimmed, expected 40"));
            }
            let hit = graph_node(&window, "Task 01")?;
            if description(&hit).contains("dimmed|") || hit.computed_opacity() < 0.99 {
                return Err("the match is dimmed".into());
            }
            if graph_node(&window, "Task 02")?.computed_opacity() > 0.5 {
                return Err("a non-match is not dimmed".into());
            }

            // Clearing it brings everything back.
            exactly(&window, "CVS.QRY.270.202.DSK", "Task 01")?.set_accessible_value("");
            settle(&window, &vault, &session, &intent_rx).await;
            if graph_nodes(&window)
                .iter()
                .any(|h| description(h).contains("dimmed|"))
            {
                return Err("still dimmed after clearing".into());
            }
            Ok(())
        },
    );
}
