//! Dewey: `SHL.TOP.140.101.DSK` — Iroh P2P sync status pill.

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

pub fn shl_top_140_101_sync_status_pill() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        window.show().unwrap();
        let bridge = window.global::<central_shell::CentralUiBridge>();

        let pill: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.TOP.140.101.DSK").collect();
        assert_eq!(pill.len(), 1);
        assert_eq!(
            pill[0].accessible_value().as_deref(),
            Some("synced|Iroh QUIC · 1 Peer")
        );

        bridge.set_sync_status_label("Offline Local Vault".into());
        bridge.set_sync_tone("offline".into());
        assert_eq!(
            pill[0].accessible_value().as_deref(),
            Some("offline|Offline Local Vault")
        );

        bridge.set_sync_status_label("Conflicts (2)".into());
        bridge.set_sync_tone("conflict".into());
        assert_eq!(
            pill[0].accessible_value().as_deref(),
            Some("conflict|Conflicts (2)")
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
