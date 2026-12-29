//! Dewey: `SHL.TOP.140.301.DSK` — the top bar sync button tracks live transport status.

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;
use ui_bridge::SyncPillStatus;

pub fn shl_top_140_301_pill_tracks_status() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell");
        central_shell::install_topbar(&window, None);
        window.show().unwrap();

        let pill: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.ENT.011.204.DSK").collect();
        assert_eq!(pill.len(), 1, "sync button missing");

        central_shell::set_topbar_sync_status(&window, SyncPillStatus::Offline);
        assert_eq!(
            pill[0].accessible_value().as_deref(),
            Some("offline|Offline")
        );

        central_shell::set_topbar_sync_status(&window, SyncPillStatus::Syncing);
        assert_eq!(
            pill[0].accessible_value().as_deref(),
            Some("syncing|Syncing")
        );

        central_shell::set_topbar_sync_status(&window, SyncPillStatus::Synced);
        assert_eq!(pill[0].accessible_value().as_deref(), Some("synced|Synced"));

        central_shell::set_topbar_sync_status(&window, SyncPillStatus::Error);
        assert_eq!(pill[0].accessible_value().as_deref(), Some("error|Error"));

        // Click the globe button — opens network settings (sprint 50).
        let clickable: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.ENT.011.204.DSK").collect();
        assert!(!clickable.is_empty());
        clickable[0]
            .single_click(slint::platform::PointerEventButton::Left)
            .await;
        let bridge = window.global::<central_shell::CentralUiBridge>();
        assert!(bridge.get_settings_modal_open());

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
