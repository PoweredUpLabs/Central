//! Dewey: `ENG.QAH.010.101.BLD` — Slint UI smoke harness.
//! Sprint 2 shell: settings entry is `CentralWin11Shell::open-settings`.
//! Dewey tags live on the Sprint 2 controls (`SHL.HST.*` / `SHL.SET.*`), not on this opener.
//! See `docs/testing/test-tags.md`.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

/// Dewey: `ENG.QAH.010.101.BLD`
pub fn eng_qah_010_101_slint_ui_smoke_harness_opens_settings() {
    // Integration-test backend may be initialized only once per process — keep a single
    // `#[test]` in this binary (or split files carefully). Sprint 2 Dewey checks live in
    // `shl_hst_*.rs` and `shl_set_*.rs`.
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        let bridge = window.global::<central_shell::CentralUiBridge>();

        assert!(
            !bridge.get_settings_modal_open(),
            "settings modal should start closed"
        );

        let matches: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralWin11Shell::open-settings")
                .collect();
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
