//! Dewey: `SHL.SPC.250.204.DSK` — widget from open object or drop (sprint 51 rebind).

use db_core::{ObjectType, VaultManager};
use ui_bridge::{SidebarIntent, UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

pub fn shl_spc_250_204_widget_from_open_or_drop() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let alpha = vault
        .create_object(SPACE, ObjectType::Note, "Alpha", None)
        .unwrap();
    let beta = vault
        .create_object(SPACE, ObjectType::Note, "Beta", None)
        .unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::OpenObject {
            object_id: alpha.id.clone(),
        },
    );
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::WidgetFromOpenObject),
    );
    assert!(
        snapshot
            .sidebar_session
            .opened_widget
            .contains(&format!("widget-from-{}", alpha.id))
            || snapshot
                .sidebar_session
                .opened_widget
                .contains("from-object:"),
        "{}",
        snapshot.sidebar_session.opened_widget
    );
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::WidgetFromDrop {
            object_id: beta.id.clone(),
        }),
    );
    assert!(
        snapshot
            .sidebar_session
            .opened_widget
            .contains("from-drop:"),
        "{}",
        snapshot.sidebar_session.opened_widget
    );
}
