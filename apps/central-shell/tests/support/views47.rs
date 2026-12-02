//! Shared helpers for sprint 47 Views UI II shell tests.
#![allow(dead_code, unused_imports)]

#[path = "views43.rs"]
mod views43;

pub use views43::*;

use db_core::{
    Condition, FilterTree, FilterValue, ObjectType, PropertyValue, VaultManager, ViewDef,
    ViewLayout,
};
use ui_bridge::views::{apply_views_intent, ViewsIntent};

/// 40 tasks across four statuses with dates spanning two months.
pub fn seed_tasks_47(vault: &mut VaultManager) -> String {
    let owner_id = seed_tasks(vault, 40);
    // Stretch dates across two months from a fixed anchor.
    let docs = vault
        .query_objects(
            SPACE,
            Some(&ObjectType::Task),
            &[],
            Some(&db_core::QueryCapability::owner()),
        )
        .expect("tasks");
    for (i, doc) in docs.iter().enumerate() {
        let day = 1 + (i % 60);
        let (month, dom) = if day <= 31 {
            (1u32, day as u32)
        } else {
            (2u32, (day - 31) as u32)
        };
        let ms = db_core::utc_day_millis(2024, month, dom.clamp(1, 28));
        vault
            .set_typed_property(&doc.id, "due", PropertyValue::DateTime(ms), true)
            .expect("due");
        if i % 7 == 0 {
            vault
                .set_typed_property(
                    &doc.id,
                    "cover",
                    PropertyValue::Text(format!("cover-{i}")),
                    true,
                )
                .expect("cover");
        }
        if i % 5 == 0 {
            vault
                .set_typed_property(
                    &doc.id,
                    "description",
                    PropertyValue::Text(format!("Desc {i}")),
                    true,
                )
                .expect("description");
        }
    }
    // Ensure kanban grouping is ready on the main view.
    let mut views = vault.views_of(&owner_id).expect("views");
    if let Some(view) = views.iter_mut().find(|v| v.id == VIEW_ID) {
        view.group_by = Some("status".into());
        view.date_property = Some("due".into());
        view.default_type_id = Some("task".into());
        let saved = view.clone();
        vault.save_view(&owner_id, &saved).expect("save");
    }
    owner_id
}

pub fn set_layout_and_settle(
    window: &central_shell::CentralWin11Shell,
    vault: &std::rc::Rc<std::cell::RefCell<VaultManager>>,
    session: &std::rc::Rc<std::cell::RefCell<ui_bridge::views::ViewsSession>>,
    intent_rx: &std::rc::Rc<std::cell::RefCell<tokio::sync::mpsc::Receiver<ui_bridge::UiIntent>>>,
    layout: &str,
) {
    invoke_set_layout(window, layout);
}

pub async fn switch_layout(
    window: &central_shell::CentralWin11Shell,
    vault: &std::rc::Rc<std::cell::RefCell<VaultManager>>,
    session: &std::rc::Rc<std::cell::RefCell<ui_bridge::views::ViewsSession>>,
    intent_rx: &std::rc::Rc<std::cell::RefCell<tokio::sync::mpsc::Receiver<ui_bridge::UiIntent>>>,
    layout: &str,
) {
    invoke_set_layout(window, layout);
    settle(window, vault, session, intent_rx).await;
}

pub fn first_task_id(vault: &VaultManager) -> String {
    vault
        .query_objects(
            SPACE,
            Some(&ObjectType::Task),
            &[],
            Some(&db_core::QueryCapability::owner()),
        )
        .expect("tasks")
        .into_iter()
        .next()
        .map(|d| d.id)
        .unwrap_or_default()
}

pub fn set_priority_filter(
    vault: &mut VaultManager,
    owner_id: &str,
    view_id: &str,
    priority: &str,
) {
    let mut views = vault.views_of(owner_id).expect("views");
    let view = views.iter_mut().find(|v| v.id == view_id).expect("view");
    view.filter = FilterTree::All {
        children: vec![FilterTree::Rule {
            property_key: "priority".into(),
            condition: Condition::Equal,
            value: FilterValue::Select(priority.into()),
        }],
    };
    let saved = view.clone();
    vault.save_view(owner_id, &saved).expect("save filter");
}

pub fn open_layout(
    vault: &mut VaultManager,
    session: &mut ui_bridge::views::ViewsSession,
    owner_id: &str,
    view_id: &str,
    layout: ViewLayout,
) {
    apply_views_intent(
        vault,
        session,
        &ViewsIntent::SetLayout {
            owner_id: owner_id.to_string(),
            view_id: view_id.to_string(),
            layout,
        },
    )
    .expect("set layout");
}
