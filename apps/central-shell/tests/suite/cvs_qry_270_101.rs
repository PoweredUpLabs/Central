//! Dewey: `CVS.QRY.270.101.DSK` — the Graph view's canvas, laid out like Anytype's
//! (Figma page 6, frame 55:10315): one bordered card filling the view, objects as dots
//! linked by lines, objects with no links in a row along the bottom, and a legend of
//! types at the bottom left. Clicking an object picks it: its links light up and the
//! objects not linked to it fade. Clicking it again lets go; double-click opens it.
//! The old list of nodes with Link and Drop buttons is gone.

#[path = "support/graph270.rs"]
mod support;

use slint::platform::PointerEventButton;
use std::cell::RefCell;
use std::rc::Rc;
use support::{
    boot_views, description, drive_views, exactly, graph_node, graph_nodes, seed_graph, settle,
    show_graph, views_bridge, with_value,
};

pub fn cvs_qry_270_101_graph_canvas() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_views(seed_graph);
    drive_views(
        boot,
        |window, vault, owner_id, view_id, session, intent_rx| async move {
            show_graph(&vault, &session, &window, &owner_id, &view_id)?;
            settle(&window, &vault, &session, &intent_rx).await;

            // One card fills the view area.
            let canvas = exactly(&window, "CVS.QRY.270.101.DSK", "nodes:41|edges:3|selected:")?;
            if canvas.size().width < 1000.0 || canvas.size().height < 500.0 {
                return Err(format!("canvas too small: {:?}", canvas.size()));
            }
            let (cx, cy) = (canvas.absolute_position().x, canvas.absolute_position().y);
            let (cw, ch) = (canvas.size().width, canvas.size().height);

            // Five linked objects as dots, the other 36 (the 40 tasks and the Tasks object itself) as rings along the bottom.
            let nodes = graph_nodes(&window);
            let linked: Vec<_> = nodes
                .iter()
                .filter(|h| {
                    h.accessible_value()
                        .unwrap_or_default()
                        .starts_with("linked|")
                })
                .collect();
            let loose: Vec<_> = nodes
                .iter()
                .filter(|h| {
                    h.accessible_value()
                        .unwrap_or_default()
                        .starts_with("unlinked|")
                })
                .collect();
            if linked.len() != 5 || loose.len() != 36 {
                return Err(format!("linked {} loose {}", linked.len(), loose.len()));
            }
            let lowest_linked = linked
                .iter()
                .map(|h| h.absolute_position().y)
                .fold(f32::MIN, f32::max);
            for h in &loose {
                let p = h.absolute_position();
                if p.y <= lowest_linked {
                    return Err("an unlinked object sits among the linked ones".into());
                }
                if p.x < cx || p.x > cx + cw || p.y > cy + ch {
                    return Err("an unlinked object is off the canvas".into());
                }
            }
            for h in &linked {
                let p = h.absolute_position();
                if p.x < cx || p.x > cx + cw || p.y < cy || p.y > cy + ch {
                    return Err("a linked object is off the canvas".into());
                }
            }

            // The legend sits at the bottom left of the card.
            let legend = exactly(&window, "CVS.QRY.270.101.DSK", "legend")?;
            let lp = legend.absolute_position();
            if lp.x > cx + 40.0 || lp.y + legend.size().height < cy + ch - 40.0 {
                return Err(format!("legend not bottom left: {lp:?}"));
            }

            // Pick Task 00: its links light up, unlinked objects fade.
            let hub = graph_node(&window, "Task 00")?;
            hub.single_click(PointerEventButton::Left).await;
            settle(&window, &vault, &session, &intent_rx).await;
            if !description(&graph_node(&window, "Task 00")?).starts_with("selected|") {
                return Err("Task 00 not picked".into());
            }
            for near in ["Task 01", "Task 02"] {
                if !description(&graph_node(&window, near)?).starts_with("near|") {
                    return Err(format!("{near} not lit"));
                }
            }
            for far in ["Task 03", "Task 10"] {
                if !description(&graph_node(&window, far)?).starts_with("faded|") {
                    return Err(format!("{far} not faded"));
                }
            }
            let picked = views_bridge(&window).get_graph_selected_id().to_string();
            exactly(
                &window,
                "CVS.QRY.270.101.DSK",
                &format!("nodes:41|edges:3|selected:{picked}"),
            )?;

            // Clicking it again lets go.
            graph_node(&window, "Task 00")?
                .single_click(PointerEventButton::Left)
                .await;
            settle(&window, &vault, &session, &intent_rx).await;
            if graph_nodes(&window).iter().any(|h| {
                let d = description(h);
                d.starts_with("selected|") || d.starts_with("faded|")
            }) {
                return Err("still picked after a second click".into());
            }

            // Double-click opens the object.
            let opened: Rc<RefCell<Vec<String>>> = Rc::default();
            let log = Rc::clone(&opened);
            views_bridge(&window).on_open_beside(move |id| log.borrow_mut().push(id.to_string()));
            let target = graph_node(&window, "Task 03")?;
            let target_id = target
                .accessible_value()
                .unwrap_or_default()
                .trim_start_matches("linked|")
                .to_string();
            target.double_click(PointerEventButton::Left).await;
            if opened.borrow().last() != Some(&target_id) {
                return Err(format!("double-click opened {:?}", opened.borrow()));
            }

            // The old dev controls are gone.
            if !with_value(&window, "CVS.QRY.270.101.DSK", "link|").is_empty() {
                return Err("old Link button still shown".into());
            }
            if i_slint_backend_testing::ElementHandle::find_by_accessible_label(
                &window,
                "CVS.QRY.280.301.DSK",
            )
            .next()
            .is_some()
            {
                return Err("old Drop strip still shown".into());
            }
            Ok(())
        },
    );
}
