//! Dewey: `SHL.TOP.140.101.DSK` — sync status pill (rebound to SyncPill).

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;
use ui_bridge::SyncPillStatus;

pub fn shl_top_140_101_sync_status_pill() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        central_shell::install_topbar(&window, None);
        window.show().unwrap();

        // Rebound control shares the SyncPill TouchArea label.
        let pill: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.TOP.140.101.DSK").collect();
        assert!(!pill.is_empty());

        central_shell::set_topbar_sync_status(&window, SyncPillStatus::Offline);
        assert_eq!(
            pill[0].accessible_value().as_deref(),
            Some("offline|Offline")
        );

        central_shell::set_topbar_sync_status(&window, SyncPillStatus::Synced);
        assert_eq!(pill[0].accessible_value().as_deref(), Some("synced|Synced"));

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
