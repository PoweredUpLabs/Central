//! Dewey: `CVS.QRY.270.201.DSK` — the Graph settings panel, as in Anytype (Figma page
//! 6, frame 59:19918). A sliders button at the top right of the card opens a 220px panel
//! titled "Graph" with Show switches (Links between objects, Unlinked objects, Labels,
//! Arrows), a Filter switch per type on the graph, and Forces sliders (Link distance,
//! Repel, Centre pull). Labels, the type filter and the forces are saved with the view.

#[path = "support/graph270.rs"]
mod support;

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use support::{
    boot_views, drive_views, exactly, graph_nodes, seed_graph, settle, show_graph, views_bridge,
};

const CODE: &str = "CVS.QRY.270.201.DSK";

pub fn cvs_qry_270_201_graph_settings_panel() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(seed_graph);
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            show_graph(&vault, &session, &window, &owner_id, &view_id)?;
            settle(&window, &vault, &session, &intent_rx).await;
            let canvas = exactly(&window, "CVS.QRY.270.101.DSK", "nodes:41|edges:3|selected:")?;
            let right = canvas.absolute_position().x + canvas.size().width;
            let top = canvas.absolute_position().y;

            // Closed at first; the button sits at the top right of the card.
            if exactly(&window, CODE, "panel").is_ok() {
                return Err("panel open before the button is pressed".into());
            }
            let button = exactly(&window, CODE, "settings")?;
            let bp = button.absolute_position();
            if bp.x < right - 60.0 || bp.y > top + 30.0 {
                return Err(format!("settings button not top right: {bp:?}"));
            }
            button.single_click(PointerEventButton::Left).await;

            // The panel: 220 wide, right-aligned under the button.
            let panel = exactly(&window, CODE, "panel")?;
            if (panel.size().width - 220.0).abs() > 1.0 {
                return Err(format!("panel width {}", panel.size().width));
            }
            if panel.absolute_position().y < bp.y + button.size().height
                || (panel.absolute_position().x + 220.0 - (bp.x + button.size().width)).abs() > 1.0
            {
                return Err("panel not under the button".into());
            }
            for text in [
                "Graph",
                "Show",
                "Links between objects",
                "Unlinked objects",
                "Labels",
                "Arrows",
                "Filter",
                "Tasks",
                "Forces",
                "Link distance",
                "Repel",
                "Centre pull",
            ] {
                if ElementHandle::find_by_accessible_label(&window, text)
                    .next()
                    .is_none()
                {
                    return Err(format!("panel misses {text}"));
                }
            }
            // No Export row until export works.
            if ElementHandle::find_by_accessible_label(&window, "Export graph")
                .next()
                .is_some()
            {
                return Err("Export graph shown but not wired".into());
            }

            // Show switches: on except Arrows.
            for (value, on) in [
                ("show:links", true),
                ("show:unlinked", true),
                ("show:labels", true),
                ("show:arrows", false),
            ] {
                if exactly(&window, CODE, value)?.accessible_checked() != Some(on) {
                    return Err(format!("{value} should start {on}"));
                }
            }
            let bridge = views_bridge(&window);
            exactly(&window, CODE, "show:links")?
                .single_click(PointerEventButton::Left)
                .await;
            exactly(&window, CODE, "show:arrows")?
                .single_click(PointerEventButton::Left)
                .await;
            if bridge.get_graph_show_links() || !bridge.get_graph_show_arrows() {
                return Err("links/arrows switches did nothing".into());
            }
            exactly(&window, CODE, "show:unlinked")?
                .single_click(PointerEventButton::Left)
                .await;
            if bridge.get_graph_show_unlinked() || graph_nodes(&window).len() != 5 {
                return Err(format!(
                    "unlinked objects still shown: {} nodes",
                    graph_nodes(&window).len()
                ));
            }

            // Labels is saved with the view.
            exactly(&window, CODE, "show:labels")?
                .single_click(PointerEventButton::Left)
                .await;
            settle(&window, &vault, &session, &intent_rx).await;
            if session
                .borrow()
                .graph_nodes_json
                .contains("\"show_label\":true")
            {
                return Err("labels still shown after switching them off".into());
            }

            // Filter: switching Tasks off empties the graph; on brings it back.
            let tasks = exactly(&window, CODE, "type:task")?;
            if tasks.accessible_checked() != Some(true) {
                return Err("Tasks filter should start on".into());
            }
            tasks.single_click(PointerEventButton::Left).await;
            settle(&window, &vault, &session, &intent_rx).await;
            if !graph_nodes(&window).is_empty() {
                return Err(format!(
                    "{} nodes left with Tasks off",
                    graph_nodes(&window).len()
                ));
            }
            if exactly(&window, CODE, "type:task")?.accessible_checked() != Some(false) {
                return Err("Tasks switch still on".into());
            }
            exactly(&window, CODE, "type:task")?
                .single_click(PointerEventButton::Left)
                .await;
            settle(&window, &vault, &session, &intent_rx).await;
            // Unlinked objects are still switched off, so the five linked ones return.
            if graph_nodes(&window).len() != 5 {
                return Err(format!(
                    "Tasks back on did not restore the graph: {} nodes, filter {:?}, types {}",
                    graph_nodes(&window).len(),
                    session.borrow().graph_type_filter_csv,
                    session.borrow().graph_types_json
                ));
            }
            if !session.borrow().graph_type_filter_csv.is_empty() {
                return Err("filter not cleared with every type on".into());
            }

            // Forces: a slider step re-lays the graph and is kept with the view.
            let before = session.borrow().graph_nodes_json.clone();
            exactly(&window, CODE, "link:55")?.invoke_accessible_increment_action();
            settle(&window, &vault, &session, &intent_rx).await;
            {
                let s = session.borrow();
                if !s.graph_forces_custom || s.graph_link_distance != 60 {
                    return Err(format!("link distance {}", s.graph_link_distance));
                }
                if s.graph_nodes_json == before {
                    return Err("graph not laid out again".into());
                }
            }
            exactly(&window, CODE, "repel:40")?.invoke_accessible_decrement_action();
            settle(&window, &vault, &session, &intent_rx).await;
            if session.borrow().graph_repel != 35 || bridge.get_graph_repel() != 35 {
                return Err("repel not saved".into());
            }
            exactly(&window, CODE, "centre:30")?;

            // The button closes it again.
            exactly(&window, CODE, "settings")?
                .single_click(PointerEventButton::Left)
                .await;
            if exactly(&window, CODE, "panel").is_ok() {
                return Err("panel still open".into());
            }
            Ok(())
        },
    );
}
