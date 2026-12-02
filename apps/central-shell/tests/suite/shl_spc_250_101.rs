//! Dewey: `SHL.SPC.250.101.DSK` — widget board vs compact links (sprint 51 rebind).

use db_core::VaultManager;
use ui_bridge::{SidebarIntent, UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

pub fn shl_spc_250_101_sidebar_widget_board_or_compact_links() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);
    assert_eq!(snapshot.sidebar_session.sidebar_mode, "widgets");

    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::SetSidebarMode {
            mode: "compact_links".into(),
        }),
    );
    assert_eq!(snapshot.sidebar_session.sidebar_mode, "compact_links");
    assert_eq!(snapshot.sprint19_mode, "compact_links");

    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::SetSidebarMode {
            mode: "widgets".into(),
        }),
    );
    assert_eq!(snapshot.sidebar_session.sidebar_mode, "widgets");
}
