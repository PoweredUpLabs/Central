//! Dewey: `SHL.SPC.250.205.DSK` — calendar / board / gallery widget layouts (sprint 51 rebind).

use db_core::{ObjectType, VaultManager};
use ui_bridge::{sidebar::WidgetKind, SidebarIntent, UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

pub fn shl_spc_250_205_widget_calendar_board_gallery() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let query = vault
        .create_object(SPACE, ObjectType::Note, "Agenda", None)
        .unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::SetWidget {
            id: "widget-layout".into(),
            kind: WidgetKind::Calendar,
            target_id: query.id,
        }),
    );
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::CycleWidgetLayout {
            widget_id: "widget-layout".into(),
        }),
    );
    assert!(
        snapshot
            .sidebar_session
            .opened_widget
            .contains("layout:board"),
        "{}",
        snapshot.sidebar_session.opened_widget
    );
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::CycleWidgetLayout {
            widget_id: "widget-layout".into(),
        }),
    );
    assert!(
        snapshot
            .sidebar_session
            .opened_widget
            .contains("layout:gallery"),
        "{}",
        snapshot.sidebar_session.opened_widget
    );
}
