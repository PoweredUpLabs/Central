//! Shared helpers for the Anytype-style Graph view tests (`CVS.QRY.270.*`).
#![allow(dead_code, unused_imports)]

#[path = "views47.rs"]
mod views47;

pub use views47::*;

use central_shell::CentralShell;
use db_core::{QueryCapability, VaultManager, ViewLayout};
use i_slint_backend_testing::ElementHandle;
use ui_bridge::views::{apply_views_intent, ViewsIntent};

/// 40 tasks (41 objects with the Tasks object itself); Task 00 links to Task 01 and Task 02, Task 03 links to Task 04.
pub fn seed_graph(vault: &mut VaultManager) {
    let _ = seed_tasks_47(vault);
    let id = |vault: &VaultManager, title: &str| {
        vault
            .query_objects(
                SPACE,
                Some(&db_core::ObjectType::Task),
                &[],
                Some(&QueryCapability::owner()),
            )
            .expect("tasks")
            .into_iter()
            .find(|d| d.title() == title)
            .map(|d| d.id)
            .expect(title)
    };
    for (from, to) in [
        ("Task 00", "Task 01"),
        ("Task 00", "Task 02"),
        ("Task 03", "Task 04"),
    ] {
        let (a, b) = (id(vault, from), id(vault, to));
        vault
            .link_without_block(
                &a,
                &b,
                db_core::sprint28::LinkOrigin::Graph,
                Some(&QueryCapability::owner()),
            )
            .expect("link");
    }
}

/// Switches the open view to the Graph layout and publishes it.
pub fn show_graph(
    vault: &std::rc::Rc<std::cell::RefCell<VaultManager>>,
    session: &std::rc::Rc<std::cell::RefCell<ui_bridge::views::ViewsSession>>,
    window: &CentralShell,
    owner_id: &str,
    view_id: &str,
) -> Result<(), String> {
    apply_views_intent(
        &mut vault.borrow_mut(),
        &mut session.borrow_mut(),
        &ViewsIntent::SetLayout {
            owner_id: owner_id.to_string(),
            view_id: view_id.to_string(),
            layout: ViewLayout::Graph,
        },
    )
    .map_err(|e| e.to_string())?;
    central_shell::publish_views_session(window, &session.borrow());
    Ok(())
}

/// Elements with `label` whose accessible value starts with `prefix`.
pub fn with_value(window: &CentralShell, label: &str, prefix: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, label)
        .filter(|h| h.accessible_value().unwrap_or_default().starts_with(prefix))
        .collect()
}

/// The one element with `label` and exactly `value`.
pub fn exactly(window: &CentralShell, label: &str, value: &str) -> Result<ElementHandle, String> {
    let found: Vec<_> = ElementHandle::find_by_accessible_label(window, label)
        .filter(|h| h.accessible_value().unwrap_or_default() == value)
        .collect();
    match found.len() {
        1 => Ok(found.into_iter().next().unwrap()),
        n => Err(format!(
            "expected one {label}@{value}, found {n}; values: {:?}",
            ElementHandle::find_by_accessible_label(window, label)
                .map(|h| h.accessible_value().unwrap_or_default().to_string())
                .filter(|v| !v.starts_with("linked|") && !v.starts_with("unlinked|"))
                .collect::<Vec<_>>()
        )),
    }
}

/// Object dots on the graph (linked and unlinked).
pub fn graph_nodes(window: &CentralShell) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, "CVS.QRY.270.101.DSK")
        .filter(|h| {
            let v = h.accessible_value().unwrap_or_default();
            v.starts_with("linked|") || v.starts_with("unlinked|")
        })
        .collect()
}

/// The dot for the object titled `title`.
pub fn graph_node(window: &CentralShell, title: &str) -> Result<ElementHandle, String> {
    graph_nodes(window)
        .into_iter()
        .find(|h| {
            h.accessible_description()
                .unwrap_or_default()
                .ends_with(&format!("|{title}"))
        })
        .ok_or_else(|| format!("no graph node {title}"))
}

pub fn description(handle: &ElementHandle) -> String {
    handle
        .accessible_description()
        .unwrap_or_default()
        .to_string()
}
