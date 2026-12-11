//! Dewey: `SHL.SPC.420.101.DSK` — New object menu row "⋯" menu.

use db_core::VaultManager;
use ui_bridge::UiViewportSnapshot;

const SPACE: &str = "space-personal-vault";

pub fn shl_spc_420_101_create_menu_row_actions() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);

    assert_eq!(snapshot.sidebar_session.default_type_key, "note");
    assert!(
        snapshot.ui_create_types.iter().any(|t| t.key == "note"),
        "New object menu must list Note"
    );
    assert!(
        !snapshot.ui_create_types.iter().any(|t| t.key == "page"),
        "New object menu must not list retired Page type"
    );

    let slint = include_str!("../../ui/sidebar/create-menu.slint");
    assert!(slint.contains("SHL.SPC.420.101.DSK"));
    assert!(slint.contains("SHL.SPC.420.201.DSK"));
    assert!(slint.contains("SHL.SPC.420.202.DSK"));
}
