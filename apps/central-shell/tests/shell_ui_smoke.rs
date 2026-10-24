//! Sprint 0 harness: Slint testing backend finds a shell control and clicks it.
//! Settings entry is `CentralWin11Shell::open-settings`. Dewey tags live on the
//! Sprint 2 controls (`SHL.HST.*` / `SHL.SET.*`), not on this opener.

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;
use slint::platform::PointerEventButton;

#[test]
fn shell_settings_control_found_by_element_id() {
    i_slint_backend_testing::init_integration_test_with_system_time();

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
