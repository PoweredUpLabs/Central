//! Sprint 0 example: Slint testing backend finds a shell control by Dewey v4 `accessible-label`.
//! See `docs/testing/test-tags.md`.

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;
use slint::platform::PointerEventButton;

const SETTINGS_DEWEY_TAG: &str = "DSK.SHL.SET.220.101";

#[test]
fn shell_settings_control_found_by_dewey_accessible_label() {
    // Integration-test backend may be initialized only once per process — keep a single
    // `#[test]` in this binary (or split files carefully).
    i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        let bridge = window.global::<central_shell::CentralUiBridge>();

        assert!(
            !bridge.get_settings_modal_open(),
            "settings modal should start closed"
        );

        let matches: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, SETTINGS_DEWEY_TAG).collect();
        assert_eq!(
            matches.len(),
            1,
            "expected exactly one control tagged {SETTINGS_DEWEY_TAG}"
        );
        assert!(matches[0].is_valid());
        assert_eq!(
            matches[0].accessible_label().as_deref(),
            Some(SETTINGS_DEWEY_TAG)
        );

        matches[0]
            .single_click(PointerEventButton::Left)
            .await;
        assert!(
            bridge.get_settings_modal_open(),
            "clicking the tagged settings control should open the settings modal"
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
