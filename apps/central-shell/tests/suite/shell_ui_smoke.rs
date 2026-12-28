//! Dewey: `DEV.TST.010.101.BLD` — Slint UI smoke harness.
//! Settings is reached from the Start menu (the Dock's apps grid), `SHL.ENT.011.142.DSK`.
//! See `docs/testing/test-tags.md`.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

/// Dewey: `DEV.TST.010.101.BLD`
pub fn dev_tst_010_101_slint_ui_smoke_harness_opens_settings() {
    // Integration-test backend may be initialized only once per process — keep a single
    // `#[test]` in this binary (or split files carefully). Sprint 2 Dewey checks live in
    // `shl_ent_*.rs` and `shl_set_*.rs`.
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        let bridge = window.global::<central_shell::CentralUiBridge>();

        assert!(
            !bridge.get_settings_modal_open(),
            "settings modal should start closed"
        );

        bridge.set_start_menu_open(true);
        slint::platform::update_timers_and_animations();
        let matches: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.ENT.011.142.DSK").collect();
        assert_eq!(matches.len(), 1, "expected the settings opener");
        matches[0].single_click(PointerEventButton::Left).await;
        assert!(
            bridge.get_settings_modal_open(),
            "clicking settings should open the settings modal"
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
