//! Dewey: `SHL.SPC.250.201.DSK` — widget kinds open targets (sprint 51 rebind).

use db_core::{ObjectType, SidebarWidgetKind, VaultManager};
use ui_bridge::{SidebarIntent, UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

pub fn shl_spc_250_201_sidebar_widgets_open_link_tree_or_list() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let daily = vault
        .create_object(SPACE, ObjectType::Note, "Daily", None)
        .unwrap();
    for title in ["Alpha", "Bravo", "Charlie", "Delta"] {
        vault
            .create_object(SPACE, ObjectType::Note, title, None)
            .unwrap();
    }
    vault
        .create_object_with_id("page-guides", SPACE, ObjectType::Page, "Guides", None)
        .unwrap();
    vault
        .create_object_with_id("page-setup", SPACE, ObjectType::Page, "Setup", None)
        .unwrap();
    vault
        .set_wiki_placement("page-guides", "", 0, true)
        .unwrap();
    vault
        .set_wiki_placement("page-setup", "page-guides", 0, false)
        .unwrap();
    let widgets = [
        (
            "widget-single",
            "Daily link",
            SidebarWidgetKind::SingleLink,
            daily.id.as_str(),
        ),
        (
            "widget-tree",
            "Page tree",
            SidebarWidgetKind::Tree,
            "page-guides",
        ),
        (
            "widget-short",
            "Short notes",
            SidebarWidgetKind::ShortList,
            "note",
        ),
        (
            "widget-compact",
            "Compact notes",
            SidebarWidgetKind::CompactList,
            "note",
        ),
        (
            "widget-type",
            "Tasks",
            SidebarWidgetKind::TypeDefault,
            "task",
        ),
    ];
    for (index, (id, title, kind, target)) in widgets.into_iter().enumerate() {
        vault
            .upsert_sidebar_widget(SPACE, id, title, kind, target, index as i64)
            .unwrap();
    }

    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);
    assert!(
        snapshot
            .sidebar_session
            .widget_kinds_digest
            .contains("ready:"),
        "{}",
        snapshot.sidebar_session.widget_kinds_digest
    );

    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::OpenWidget {
            widget_id: "widget-single".into(),
        }),
    );
    assert!(
        snapshot.sidebar_session.opened_widget.contains("Daily"),
        "{}",
        snapshot.sidebar_session.opened_widget
    );
}
