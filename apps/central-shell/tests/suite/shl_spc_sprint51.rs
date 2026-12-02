//! Sprint 51 acceptance — sidebar create menu, types, widgets, bin, delete space.

use db_core::{ObjectType, VaultManager, SOURCE_TEMPLATE_ID_KEY};
use ui_bridge::{sidebar::WidgetKind, SidebarIntent, UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

fn snap(vault: &mut VaultManager) -> UiViewportSnapshot {
    UiViewportSnapshot::from_vault(vault, SPACE)
}

fn apply(snapshot: &mut UiViewportSnapshot, vault: &mut VaultManager, intent: SidebarIntent) {
    snapshot.apply_intent_with_vault(vault, &UiIntent::Sidebar(intent));
}

/// Dewey: `SHL.SPC.110.301.DSK`
pub fn shl_spc_110_301_create_menu_uses_default_template() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let template = vault
        .create_type_template(SPACE, "note", "Note template", Default::default(), true)
        .unwrap();

    let mut snapshot = snap(&mut vault);
    apply(
        &mut snapshot,
        &mut vault,
        SidebarIntent::CreateObject {
            type_id: "note".into(),
            template_id: None,
        },
    );
    assert!(
        snapshot.sidebar_session.last_error.is_empty(),
        "{}",
        snapshot.sidebar_session.last_error
    );
    assert!(
        snapshot.sidebar_session.create_used_template,
        "expected default template to apply"
    );
    assert_eq!(
        snapshot.sidebar_session.create_template_id, template.id,
        "template id"
    );
    let created = vault
        .get_object(&snapshot.sidebar_session.create_result_id)
        .unwrap()
        .expect("created");
    let stamped = created
        .public_properties
        .get(SOURCE_TEMPLATE_ID_KEY)
        .and_then(|v| match v {
            db_core::PropertyValue::Text(s) => Some(s.as_str()),
            _ => None,
        });
    assert_eq!(stamped, Some(template.id.as_str()));
}

/// Dewey: `SHL.SPC.110.302.DSK`
pub fn shl_spc_110_302_empty_types_hidden_by_default() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    vault
        .create_custom_type(SPACE, "EmptyKind", Vec::new())
        .unwrap();
    vault
        .create_object(SPACE, ObjectType::Note, "Has rows", None)
        .unwrap();

    let mut snapshot = snap(&mut vault);
    assert!(
        !snapshot.sidebar_session.show_empty_types,
        "empty types hidden by default"
    );
    assert!(
        snapshot
            .sidebar_session
            .types_digest
            .contains("show-empty:0"),
        "{}",
        snapshot.sidebar_session.types_digest
    );
    assert!(
        snapshot
            .sidebar_session
            .types_digest
            .contains("empty:emptykind")
            || snapshot.sidebar_session.types_digest.contains("emptykind"),
        "{}",
        snapshot.sidebar_session.types_digest
    );
    assert!(
        !snapshot
            .ui_object_types
            .iter()
            .any(|t| t.key == "emptykind"),
        "empty type should not appear in ui types"
    );

    apply(
        &mut snapshot,
        &mut vault,
        SidebarIntent::SetShowEmptyTypes { show: true },
    );
    assert!(snapshot.sidebar_session.show_empty_types);
    assert!(
        snapshot
            .ui_object_types
            .iter()
            .any(|t| t.key == "emptykind"),
        "empty type appears after toggle"
    );
}

/// Dewey: `SHL.SPC.250.301.DSK`
pub fn shl_spc_250_301_widget_from_drop() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let open = vault
        .create_object(SPACE, ObjectType::Note, "Alpha", None)
        .unwrap();
    let dropped = vault
        .create_object(SPACE, ObjectType::Note, "Beta", None)
        .unwrap();
    let mut snapshot = snap(&mut vault);
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::OpenObject {
            object_id: open.id.clone(),
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        SidebarIntent::WidgetFromOpenObject,
    );
    assert!(
        snapshot
            .sidebar_session
            .opened_widget
            .contains("from-object:"),
        "{}",
        snapshot.sidebar_session.opened_widget
    );
    apply(
        &mut snapshot,
        &mut vault,
        SidebarIntent::WidgetFromDrop {
            object_id: dropped.id.clone(),
        },
    );
    assert!(
        snapshot
            .sidebar_session
            .opened_widget
            .contains("from-drop:"),
        "{}",
        snapshot.sidebar_session.opened_widget
    );
    let widgets = vault.list_sidebar_widgets(SPACE).unwrap();
    assert!(widgets.len() >= 2, "{widgets:?}");
}

/// Dewey: `SHL.SPC.250.302.DSK`
pub fn shl_spc_250_302_widget_kinds_open_targets() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let daily = vault
        .create_object(SPACE, ObjectType::Note, "Daily", None)
        .unwrap();
    for title in ["Alpha", "Bravo", "Charlie"] {
        vault
            .create_object(SPACE, ObjectType::Note, title, None)
            .unwrap();
    }
    let mut snapshot = snap(&mut vault);
    let kinds = [
        ("w-link", WidgetKind::Link, daily.id.as_str()),
        ("w-tree", WidgetKind::Tree, daily.id.as_str()),
        ("w-list", WidgetKind::List, "note"),
        ("w-compact", WidgetKind::CompactList, "note"),
        ("w-type", WidgetKind::TypeDefault, "task"),
    ];
    for (id, kind, target) in kinds {
        apply(
            &mut snapshot,
            &mut vault,
            SidebarIntent::SetWidget {
                id: id.into(),
                kind,
                target_id: target.into(),
            },
        );
    }
    assert!(
        snapshot
            .sidebar_session
            .widget_kinds_digest
            .contains("link")
            && snapshot
                .sidebar_session
                .widget_kinds_digest
                .contains("tree")
            && snapshot
                .sidebar_session
                .widget_kinds_digest
                .contains("list")
            && snapshot
                .sidebar_session
                .widget_kinds_digest
                .contains("compact_list")
            && snapshot
                .sidebar_session
                .widget_kinds_digest
                .contains("type_default"),
        "{}",
        snapshot.sidebar_session.widget_kinds_digest
    );
    apply(
        &mut snapshot,
        &mut vault,
        SidebarIntent::OpenWidget {
            widget_id: "w-link".into(),
        },
    );
    assert!(
        snapshot.sidebar_session.opened_widget.contains("Daily")
            || snapshot
                .sidebar_session
                .opened_widget
                .contains("single_link"),
        "{}",
        snapshot.sidebar_session.opened_widget
    );
}

/// Dewey: `SHL.SPC.240.301.DSK`
pub fn shl_spc_240_301_bin_bulk_actions() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let mut ids = Vec::new();
    for title in ["Alpha", "Bravo", "Charlie", "Delta"] {
        let doc = vault
            .create_object(SPACE, ObjectType::Note, title, None)
            .unwrap();
        vault.move_object_to_bin(&doc.id).unwrap();
        ids.push(doc.id);
    }
    let mut snapshot = snap(&mut vault);
    apply(&mut snapshot, &mut vault, SidebarIntent::SelectAllBin);
    assert_eq!(
        snapshot
            .sidebar_session
            .bin_selected_csv
            .split(',')
            .filter(|s| !s.is_empty())
            .count(),
        4
    );
    apply(
        &mut snapshot,
        &mut vault,
        SidebarIntent::RestoreFromBin {
            ids: vec![ids[0].clone(), ids[1].clone()],
        },
    );
    assert!(vault.get_object(&ids[0]).unwrap().is_some());
    assert!(!vault.is_object_archived(&ids[0]).unwrap());
    apply(
        &mut snapshot,
        &mut vault,
        SidebarIntent::PurgeFromBin {
            ids: vec![ids[2].clone(), ids[3].clone()],
        },
    );
    assert!(vault.get_object(&ids[2]).unwrap().is_none());
    assert!(vault.list_bin_items(SPACE).unwrap().is_empty());
}

/// Dewey: `SHL.SPC.110.303.DSK`
pub fn shl_spc_110_303_delete_space_confirmed() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let created = vault.create_space("Workshop", true).expect("create space");
    let space_id = created.space_id.clone();
    let name = vault.space_profile(&space_id).unwrap().name;
    vault
        .create_object(&space_id, ObjectType::Note, "Local note", None)
        .unwrap();

    let mut snapshot = snap(&mut vault);
    apply(
        &mut snapshot,
        &mut vault,
        SidebarIntent::DeleteSpace {
            space_id: space_id.clone(),
            confirm: false,
        },
    );
    assert!(snapshot.sidebar_session.delete_confirm_open);
    assert_eq!(
        snapshot.sidebar_session.delete_space_result,
        "confirm_required"
    );
    assert!(
        vault
            .list_spaces()
            .unwrap()
            .iter()
            .any(|s| s.space_id == space_id),
        "space still listed before confirm"
    );

    apply(
        &mut snapshot,
        &mut vault,
        SidebarIntent::DeleteSpaceNamed {
            space_id: space_id.clone(),
            typed_name: name,
        },
    );
    assert_eq!(snapshot.sidebar_session.delete_space_result, "deleted");
    assert!(
        !vault
            .list_spaces()
            .unwrap()
            .iter()
            .any(|s| s.space_id == space_id),
        "space removed from account list"
    );
}
